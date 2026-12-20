use aj_models::{
    contests::{
        ContestPost, ContestPostRequest, ContestRequest, HideMode, LeaderboardRow,
        PublicContestConfig,
    },
    errors::AdaJudgeError,
    problems::{ProblemQuestion, ProblemTestingType, ProblemType, PublicProblemConfig, Subgroup},
    testing::Language,
};
use jiff_sqlx::Timestamp as SqlxTimestamp;
use models::problems::DatabaseProblemConfig;
use sqlx::{PgPool, types::Json};

struct DatabaseContest {
    id: i64,
    owner_id: Option<i64>,
    owner_login: Option<String>,
    name_ru: String,
    name_en: String,
    starts_at: Option<SqlxTimestamp>,
    finishes_at: Option<SqlxTimestamp>,
    statements_url_ru: String,
    statements_url_en: String,
    editorial_url_ru: String,
    editorial_url_en: String,
    hidden: bool,
    upsolving_enabled: bool,
    solutions_hidden: HideMode,
    leaderboard_hidden: HideMode,
    co_authors: Vec<i64>,
    created_at: SqlxTimestamp,
}

impl From<DatabaseContest> for PublicContestConfig {
    fn from(value: DatabaseContest) -> Self {
        Self {
            id: value.id,
            owner_id: value.owner_id,
            owner_login: value.owner_login,
            name_ru: value.name_ru,
            name_en: value.name_en,
            starts_at: value.starts_at.map(Into::into),
            finishes_at: value.finishes_at.map(Into::into),
            statements_url_ru: value.statements_url_ru,
            statements_url_en: value.statements_url_en,
            editorial_url_ru: value.editorial_url_ru,
            editorial_url_en: value.editorial_url_en,
            hidden: value.hidden,
            upsolving_enabled: value.upsolving_enabled,
            solutions_hidden: value.solutions_hidden,
            leaderboard_hidden: value.leaderboard_hidden,
            co_authors: value.co_authors,
            created_at: value.created_at.into(),
        }
    }
}

pub enum GetContestsScope {
    User(i64),
    NotHidden(i64),
    All,
}

pub async fn get_leaderboard(
    pool: &PgPool,
    contest_id: i64,
    include_unofficial: bool,
) -> Result<Vec<LeaderboardRow>, AdaJudgeError> {
    let leaderboard = if include_unofficial {
        sqlx::query_as!(
            LeaderboardRow,
            r#"with default_ranked as (
                    select
                        s.user_id,
                        s.problem_id,
                        s.score,
                        row_number() over (
                            partition by s.user_id, s.problem_id
                            order by s.score desc
                        ) as rn
                    from submissions s
                    join problems p on p.id = s.problem_id
                    join contests c on c.id = p.contest_id
                    where p.contest_id = $1 and p.testing_type = 'ioi'
                ),
                default_best as (
                    select user_id, problem_id, score
                    from default_ranked
                    where rn = 1
                ),
                merge_subgroups_best_raw as (
                    select
                        s.user_id,
                        s.problem_id,
                        ssr.subgroup_index,
                        max(ssr.score) as best_score
                    from submissions s
                    join submissions_subgroups_results ssr on ssr.submission_id = s.id
                    join problems p on p.id = s.problem_id
                    join contests c on c.id = p.contest_id
                    where p.contest_id = $1
                        and p.testing_type = 'ioi_merge_subgroups'
                    group by s.user_id, s.problem_id, ssr.subgroup_index
                ),
                merge_subgroups_best as (
                    select
                        user_id,
                        problem_id,
                        sum(best_score)::int as score
                    from merge_subgroups_best_raw
                    group by user_id, problem_id
                ),
                best as (
                    select * from default_best
                    union all
                    select * from merge_subgroups_best
                ),
                users as (
                    select distinct s.user_id, u.login
                    from submissions s
                    join users u on u.id = s.user_id
                    join problems p on p.id = s.problem_id
                    join contests c on c.id = p.contest_id
                    where p.contest_id = $1
                ),
                contest_problems as (
                    select id, index
                    from problems
                    where contest_id = $1
                )
                select
                    u.user_id as "user_id!",
                    u.login as user_login,
                    array_agg(
                        b.score::double precision
                        order by p.index
                    ) as "scores!: Vec<Option<f64>>",
                    sum(b.score) as "total_score!"
                from users u
                cross join contest_problems p
                left join best b
                    on b.user_id = u.user_id
                    and b.problem_id = p.id
                group by u.user_id, user_login
                order by 4 desc"#,
            contest_id
        )
        .fetch_all(pool)
        .await
        .map_err(|e| match e {
            sqlx::Error::RowNotFound => AdaJudgeError::NotFound,
            _ => AdaJudgeError::Internal,
        })?
    } else {
        sqlx::query_as!(
            LeaderboardRow,
            r#"with default_ranked as (
                select
                    s.user_id,
                    s.problem_id,
                    s.score,
                    row_number() over (
                        partition by s.user_id, s.problem_id
                        order by s.score desc
                    ) as rn
                from submissions s
                join problems p on p.id = s.problem_id
                join contests c on c.id = p.contest_id
                where p.contest_id = $1 and p.testing_type = 'ioi'
                    and s.created_at >= coalesce(c.starts_at, '-infinity'::timestamptz)
                    and s.created_at <= coalesce(c.finishes_at, 'infinity'::timestamptz)
            ),
            default_best as (
                select user_id, problem_id, score
                from default_ranked
                where rn = 1
            ),
            merge_subgroups_best_raw as (
                select
                    s.user_id,
                    s.problem_id,
                    ssr.subgroup_index,
                    max(ssr.score) as best_score
                from submissions s
                join submissions_subgroups_results ssr on ssr.submission_id = s.id
                join problems p on p.id = s.problem_id
                join contests c on c.id = p.contest_id
                where p.contest_id = $1
                    and p.testing_type = 'ioi_merge_subgroups'
                    and s.created_at >= coalesce(c.starts_at, '-infinity'::timestamptz)
                    and s.created_at <= coalesce(c.finishes_at, 'infinity'::timestamptz)
                group by s.user_id, s.problem_id, ssr.subgroup_index
            ),
            merge_subgroups_best as (
                select
                    user_id,
                    problem_id,
                    sum(best_score)::int as score
                from merge_subgroups_best_raw
                group by user_id, problem_id
            ),
            best as (
                select * from default_best
                union all
                select * from merge_subgroups_best
            ),
            users as (
                select distinct s.user_id, u.login
                from submissions s
                join users u on u.id = s.user_id
                join problems p on p.id = s.problem_id
                join contests c on c.id = p.contest_id
                where p.contest_id = $1
                    and s.created_at >= coalesce(c.starts_at, '-infinity'::timestamptz)
                    and s.created_at <= coalesce(c.finishes_at, 'infinity'::timestamptz)
            ),
            contest_problems as (
                select id, index
                from problems
                where contest_id = $1
            )
            select
                u.user_id as "user_id!",
                u.login as user_login,
                array_agg(
                    b.score::double precision
                    order by p.index
                ) as "scores!: Vec<Option<f64>>",
                sum(b.score) as "total_score!"
            from users u
            cross join contest_problems p
            left join best b
                on b.user_id = u.user_id
                and b.problem_id = p.id
            group by u.user_id, user_login
            order by 4 desc"#,
            contest_id
        )
        .fetch_all(pool)
        .await
        .map_err(|e| match e {
            sqlx::Error::RowNotFound => AdaJudgeError::NotFound,
            _ => AdaJudgeError::Internal,
        })?
    };

    Ok(leaderboard)
}

pub async fn get_problems(
    pool: &PgPool,
    contest_id: i64,
) -> Result<Vec<PublicProblemConfig>, AdaJudgeError> {
    let problems = sqlx::query_as!(
        DatabaseProblemConfig,
        r#"select
                c.id,
                c.owner_id as "owner_id?",
                users.login as "owner_login?",
                c.type as "type!: ProblemType",
                c.testing_type as "testing_type!: ProblemTestingType",
                c.contest_id as "contest_id!",
                c.index,
                c.name_ru,
                c.name_en,
                c.time_limit_ms,
                c.memory_limit_mb,
                c.checker_path,
                c.checker_lang as "checker_lang!: Language",
                c.tests_path,
                c.created_at,
                coalesce(
                    json_agg(
                        json_build_object(
                            'type', v.type,
                            'tests', v.tests,
                            'score', v.score,
                            'score_per_test', v.score_per_test,
                            'required', v.required
                        ) order by v.subgroup_index
                    ) filter (where v.problem_id is not null),
                    '[]'
                ) as "subgroups!: Json<Vec<Subgroup>>"
            from problems c
            left join problems_subgroups v on v.problem_id = c.id
            left join users on users.id = c.owner_id
            where c.contest_id = $1
            group by c.id, users.login
            order by index"#,
        contest_id
    )
    .fetch_all(pool)
    .await
    .map_err(|e| match e {
        sqlx::Error::RowNotFound => AdaJudgeError::NotFound,
        _ => AdaJudgeError::Internal,
    })?
    .iter()
    .map(|x| x.clone().into())
    .collect();

    Ok(problems)
}

pub async fn get_contests(
    pool: &PgPool,
    scope: GetContestsScope,
) -> Result<Vec<PublicContestConfig>, AdaJudgeError> {
    let contests = match scope {
        GetContestsScope::All => sqlx::query_as!(
            DatabaseContest,
            r#"select
                    c.id,
                    c.owner_id as "owner_id?",
                    users.login as "owner_login?",
                    c.name_ru as "name_ru!",
                    c.name_en as "name_en!",
                    c.statements_url_ru as "statements_url_ru!",
                    c.editorial_url_ru as "editorial_url_ru!",
                    c.statements_url_en as "statements_url_en!",
                    c.editorial_url_en as "editorial_url_en!",
                    c.starts_at as "starts_at?",
                    c.finishes_at as "finishes_at?",
                    c.hidden,
                    c.upsolving_enabled,
                    c.solutions_hidden as "solutions_hidden!: HideMode",
                    c.leaderboard_hidden as "leaderboard_hidden!: HideMode",
                    c.created_at,
                    coalesce(
                        array_agg(co.user_id) filter (where co.user_id is not null),
                        '{}'
                    ) as "co_authors!" from contests c
                    left join contests_co_authors co on co.contest_id = c.id
                    left join users on users.id = c.owner_id
                    group by c.id, users.login
                    order by c.id desc"#,
        )
        .fetch_all(pool)
        .await
        .map_err(|e| match e {
            sqlx::Error::RowNotFound => AdaJudgeError::NotFound,
            _ => AdaJudgeError::Internal,
        })?,

        GetContestsScope::NotHidden(user_id) => sqlx::query_as!(
            DatabaseContest,
            r#"select
                    c.id,
                    c.owner_id as "owner_id?",
                    users.login as "owner_login?",
                    c.name_ru as "name_ru!",
                    c.name_en as "name_en!",
                    c.statements_url_ru as "statements_url_ru!",
                    c.editorial_url_ru as "editorial_url_ru!",
                    c.statements_url_en as "statements_url_en!",
                    c.editorial_url_en as "editorial_url_en!",
                    c.starts_at as "starts_at?",
                    c.finishes_at as "finishes_at?",
                    c.hidden,
                    c.upsolving_enabled,
                    c.solutions_hidden as "solutions_hidden!: HideMode",
                    c.leaderboard_hidden as "leaderboard_hidden!: HideMode",
                    c.created_at,
                    coalesce(
                        array_agg(co.user_id) filter (where co.user_id is not null),
                        '{}'
                    ) as "co_authors!" from contests c
                    left join contests_co_authors co on co.contest_id = c.id
                    left join users on users.id = c.owner_id
                    where not c.hidden or c.owner_id = $1
                    or exists(
                        select 1 from contests_co_authors
                        where contest_id = c.id
                            and user_id = $1
                    )
                    group by c.id, users.login
                    order by c.id desc"#,
            user_id
        )
        .fetch_all(pool)
        .await
        .map_err(|e| match e {
            sqlx::Error::RowNotFound => AdaJudgeError::NotFound,
            _ => AdaJudgeError::Internal,
        })?,

        GetContestsScope::User(user_id) => sqlx::query_as!(
            DatabaseContest,
            r#"select
                    c.id,
                    c.owner_id as "owner_id?",
                    users.login as "owner_login?",
                    c.name_ru as "name_ru!",
                    c.name_en as "name_en!",
                    c.statements_url_ru as "statements_url_ru!",
                    c.editorial_url_ru as "editorial_url_ru!",
                    c.statements_url_en as "statements_url_en!",
                    c.editorial_url_en as "editorial_url_en!",
                    c.starts_at as "starts_at?",
                    c.finishes_at as "finishes_at?",
                    c.hidden,
                    c.upsolving_enabled,
                    c.solutions_hidden as "solutions_hidden!: HideMode",
                    c.leaderboard_hidden as "leaderboard_hidden!: HideMode",
                    c.created_at,
                    coalesce(
                        array_agg(co.user_id) filter (where co.user_id is not null),
                        '{}'
                    ) as "co_authors!" from contests c
                    left join contests_co_authors co on co.contest_id = c.id
                    left join users on users.id = c.owner_id
                    where c.owner_id = $1
                    group by c.id, users.login
                    order by c.id desc"#,
            user_id,
        )
        .fetch_all(pool)
        .await
        .map_err(|e| match e {
            sqlx::Error::RowNotFound => AdaJudgeError::NotFound,
            _ => AdaJudgeError::Internal,
        })?,
    };

    Ok(contests.into_iter().map(Into::into).collect())
}

pub async fn get_contest(
    pool: &PgPool,
    contest_id: i64,
) -> Result<PublicContestConfig, AdaJudgeError> {
    sqlx::query_as!(
        DatabaseContest,
        r#"select
                c.id,
                c.owner_id as "owner_id?",
                users.login as "owner_login?",
                c.name_ru as "name_ru!",
                c.name_en as "name_en!",
                c.statements_url_ru as "statements_url_ru!",
                c.editorial_url_ru as "editorial_url_ru!",
                c.statements_url_en as "statements_url_en!",
                c.editorial_url_en as "editorial_url_en!",
                c.starts_at as "starts_at?",
                c.finishes_at as "finishes_at?",
                c.hidden,
                c.upsolving_enabled,
                c.solutions_hidden as "solutions_hidden!: HideMode",
                c.leaderboard_hidden as "leaderboard_hidden!: HideMode",
                c.created_at,
                coalesce(
                    array_agg(co.user_id) filter (where co.user_id is not null),
                    '{}'
                ) as "co_authors!" from contests c
                left join contests_co_authors co on co.contest_id = c.id
                left join users on users.id = c.owner_id
                where c.id = $1
                group by c.id, users.login"#,
        contest_id
    )
    .fetch_one(pool)
    .await
    .map_err(|e| match e {
        sqlx::Error::RowNotFound => AdaJudgeError::NotFound,
        _ => AdaJudgeError::Internal,
    })
    .map(Into::into)
}

pub async fn create_contest(
    pool: &PgPool,
    user_id: i64,
    contest: &ContestRequest,
) -> Result<i64, AdaJudgeError> {
    let mut tx = pool.begin().await.map_err(|_| AdaJudgeError::Internal)?;

    let contest_id: i64 = sqlx::query_scalar!(
        r#"insert into contests
            (owner_id, name_ru, name_en, starts_at,
            finishes_at, statements_url_ru, editorial_url_ru, statements_url_en, editorial_url_en, hidden,
            upsolving_enabled, solutions_hidden, leaderboard_hidden) values ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13) returning id"#,
            user_id,
            &contest.name_ru,
            &contest.name_en,
            contest.starts_at.map(SqlxTimestamp::from),
            contest.finishes_at.map(SqlxTimestamp::from),
            &contest.statements_url_ru,
            &contest.editorial_url_ru,
            &contest.statements_url_en,
            &contest.editorial_url_en,
            contest.hidden,
            contest.upsolving_enabled,
            contest.solutions_hidden.clone() as HideMode,
            contest.leaderboard_hidden.clone() as HideMode,
        )
        .fetch_one(&mut *tx)
        .await
        .map_err(|_| AdaJudgeError::Internal)?;

    for user_id in &contest.co_authors {
        sqlx::query!(
            r#"insert into contests_co_authors (contest_id, user_id) values ($1, $2)"#,
            contest_id,
            user_id
        )
        .execute(&mut *tx)
        .await
        .map_err(|_| AdaJudgeError::Internal)?;
    }

    tx.commit().await.map_err(|_| AdaJudgeError::Internal)?;

    Ok(contest_id)
}

pub async fn update_contest(
    pool: &PgPool,
    contest_id: i64,
    contest: &ContestRequest,
) -> Result<(), AdaJudgeError> {
    let mut tx = pool.begin().await.map_err(|_| AdaJudgeError::Internal)?;

    sqlx::query!(r#"update contests set name_ru = $1, name_en = $2, starts_at = $3,
                    finishes_at = $4, statements_url_ru = $5, editorial_url_ru = $6, statements_url_en = $7,
                    editorial_url_en = $8, hidden = $9, upsolving_enabled = $10,
                    solutions_hidden = $11, leaderboard_hidden = $12 where id = $13"#,
                        &contest.name_ru,
                        &contest.name_en,
                        contest.starts_at.map(SqlxTimestamp::from),
                        contest.finishes_at.map(SqlxTimestamp::from),
                        &contest.statements_url_ru,
                        &contest.editorial_url_ru,
                        &contest.statements_url_en,
                        &contest.editorial_url_en,
                        contest.hidden,
                        contest.upsolving_enabled,
                        contest.solutions_hidden.clone() as HideMode,
                        contest.leaderboard_hidden.clone() as HideMode,
                        contest_id
            )
            .execute(&mut *tx)
            .await
            .map_err(|e| match e {
            sqlx::Error::RowNotFound => AdaJudgeError::NotFound,
            _ => AdaJudgeError::Internal,
        })?;

    sqlx::query!(
        r#"delete from contests_co_authors where contest_id = $1"#,
        contest_id
    )
    .execute(&mut *tx)
    .await
    .map_err(|e| match e {
        sqlx::Error::RowNotFound => AdaJudgeError::NotFound,
        _ => AdaJudgeError::Internal,
    })?;

    for user_id in &contest.co_authors {
        sqlx::query!(
            r#"insert into contests_co_authors (contest_id, user_id) values ($1, $2)"#,
            contest_id,
            user_id
        )
        .execute(&mut *tx)
        .await
        .map_err(|_| AdaJudgeError::Internal)?;
    }

    tx.commit().await.map_err(|_| AdaJudgeError::Internal)?;

    Ok(())
}

pub async fn delete_contest(pool: &PgPool, contest_id: i64) -> Result<(), AdaJudgeError> {
    sqlx::query!(r#"delete from contests where id = $1"#, contest_id)
        .execute(pool)
        .await
        .map_err(|e| match e {
            sqlx::Error::RowNotFound => AdaJudgeError::NotFound,
            _ => AdaJudgeError::Internal,
        })?;

    Ok(())
}

pub async fn create_contest_post(
    pool: &PgPool,
    user_id: i64,
    contest_id: i64,
    post: &ContestPostRequest,
) -> Result<i64, AdaJudgeError> {
    let post_id = sqlx::query_scalar!(
        r#"insert into contests_posts (owner_id, contest_id, title_ru,
            text_ru, title_en, text_en) values ($1, $2, $3, $4, $5, $6) returning id"#,
        user_id,
        contest_id,
        &post.title_ru,
        &post.text_ru,
        &post.title_en,
        &post.text_en
    )
    .fetch_one(pool)
    .await
    .map_err(|_| AdaJudgeError::Internal)?;

    Ok(post_id)
}

pub async fn update_contest_post(
    pool: &PgPool,
    post_id: i64,
    post: &ContestPostRequest,
) -> Result<(), AdaJudgeError> {
    sqlx::query!(
        r#"update contests_posts set title_ru = $1, text_ru = $2,
                    title_en = $3, text_en = $4 where id = $5"#,
        &post.title_ru,
        &post.text_ru,
        &post.title_en,
        &post.text_en,
        post_id
    )
    .bind(post_id)
    .execute(pool)
    .await
    .map_err(|e| match e {
        sqlx::Error::RowNotFound => AdaJudgeError::NotFound,
        _ => AdaJudgeError::Internal,
    })?;

    Ok(())
}

pub async fn delete_contest_post(pool: &PgPool, post_id: i64) -> Result<(), AdaJudgeError> {
    sqlx::query!(r#"delete from contests_posts where id = $1"#, post_id)
        .execute(pool)
        .await
        .map_err(|e| match e {
            sqlx::Error::RowNotFound => AdaJudgeError::NotFound,
            _ => AdaJudgeError::Internal,
        })?;

    Ok(())
}

pub async fn get_contest_post(pool: &PgPool, post_id: i64) -> Result<ContestPost, AdaJudgeError> {
    sqlx::query_as!(
        ContestPost,
        r#"select * from (
            select c.id as "id!",
            c.owner_id as "owner_id!",
            users.login as "owner_login",
            c.contest_id as "contest_id!",
            c.title_ru, c.title_en,
            c.text_ru, c.text_en, c.created_at
            from contests_posts c
            join users on users.id = c.owner_id
        ) q
        where q."id!" = $1"#,
        post_id
    )
    .fetch_one(pool)
    .await
    .map_err(|e| match e {
        sqlx::Error::RowNotFound => AdaJudgeError::NotFound,
        _ => AdaJudgeError::Internal,
    })
}

pub async fn get_contest_posts(
    pool: &PgPool,
    contest_id: i64,
) -> Result<Vec<ContestPost>, AdaJudgeError> {
    let posts = sqlx::query_as!(
        ContestPost,
        r#"select c.id as "id!",
        c.owner_id as "owner_id!",
        users.login as "owner_login",
        c.contest_id as "contest_id!",
        c.title_ru, c.title_en,
        c.text_ru, c.text_en, c.created_at
        from contests_posts c
        join users on users.id = c.owner_id where c.contest_id = $1 order by c.id desc"#,
        contest_id
    )
    .fetch_all(pool)
    .await
    .map_err(|e| match e {
        sqlx::Error::RowNotFound => AdaJudgeError::NotFound,
        _ => AdaJudgeError::Internal,
    })?;

    Ok(posts)
}

pub async fn get_problems_questions(
    pool: &PgPool,
    user_id: Option<i64>,
    contest_id: i64,
) -> Result<Vec<ProblemQuestion>, AdaJudgeError> {
    let questions = match user_id {
        None => sqlx::query_as!(
            ProblemQuestion,
            r#"select c.id as "id!",
            c.owner_id as "owner_id!",
            users.login as "owner_login",
            c.problem_id as "problem_id!",
            c.title,
            c.text,
            c.answer,
            c.created_at
            from problems_questions c
            join users on users.id = c.owner_id
            join problems on problems.id = c.problem_id
            where problems.contest_id = $1 order by c.id desc"#,
            contest_id
        )
        .fetch_all(pool)
        .await
        .map_err(|e| match e {
            sqlx::Error::RowNotFound => AdaJudgeError::NotFound,
            _ => AdaJudgeError::Internal,
        })?,
        Some(user_id) => sqlx::query_as!(
            ProblemQuestion,
            r#"select c.id as "id!",
            c.owner_id as "owner_id!",
            users.login as "owner_login",
            c.problem_id as "problem_id!",
            c.title,
            c.text,
            c.answer,
            c.created_at
            from problems_questions c
            join users on users.id = c.owner_id
            join problems on problems.id = c.problem_id
            where c.owner_id = $1 and problems.contest_id = $2 order by c.id desc"#,
            user_id,
            contest_id
        )
        .fetch_all(pool)
        .await
        .map_err(|e| match e {
            sqlx::Error::RowNotFound => AdaJudgeError::NotFound,
            _ => AdaJudgeError::Internal,
        })?,
    };

    Ok(questions)
}
