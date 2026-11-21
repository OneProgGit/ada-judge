use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Serialize, Deserialize)]
#[cfg_attr(feature = "sqlx", derive(sqlx::FromRow))]
pub struct LeaderboardRow {
    pub user_id: i64,
    pub user_login: String,
    pub scores: Vec<Option<f64>>,
    pub total_score: f64,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[allow(clippy::struct_excessive_bools)]
pub struct ContestRequest {
    pub name_ru: String,
    pub name_en: String,
    pub starts_at: Option<DateTime<Utc>>,
    pub finishes_at: Option<DateTime<Utc>>,
    pub statements_url_ru: String,
    pub statements_url_en: String,
    pub editorial_url_ru: String,
    pub editorial_url_en: String,
    pub hidden: bool,
    pub upsolving_enabled: bool,
    pub solutions_hidden: HideMode,
    pub leaderboard_hidden: HideMode,
    pub co_authors: Vec<i64>,
}

#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
#[cfg_attr(feature = "sqlx", derive(sqlx::Type))]
#[cfg_attr(
    feature = "sqlx",
    sqlx(type_name = "hide_mode", rename_all = "snake_case")
)]
#[serde(rename_all = "snake_case")]
pub enum HideMode {
    NotHidden,
    UntilContestFinished,
    Always,
}

impl HideMode {
    #[must_use]
    pub fn hidden(&self, finishes_at: Option<DateTime<Utc>>) -> bool {
        let now = Utc::now();

        match self {
            Self::NotHidden => false,
            Self::UntilContestFinished => finishes_at.is_some_and(|finishes_at| now < finishes_at),
            Self::Always => true,
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[cfg_attr(feature = "sqlx", derive(sqlx::FromRow))]
#[allow(clippy::struct_excessive_bools)]
pub struct PublicContestConfig {
    pub id: i64,
    pub owner_id: Option<i64>,
    pub owner_login: Option<String>,
    pub name_ru: String,
    pub name_en: String,
    pub starts_at: Option<DateTime<Utc>>,
    pub finishes_at: Option<DateTime<Utc>>,
    pub statements_url_ru: String,
    pub statements_url_en: String,
    pub editorial_url_ru: String,
    pub editorial_url_en: String,
    pub hidden: bool,
    pub upsolving_enabled: bool,
    pub solutions_hidden: HideMode,
    pub leaderboard_hidden: HideMode,
    pub co_authors: Vec<i64>,
    pub created_at: DateTime<Utc>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ContestPostRequest {
    pub title_ru: String,
    pub title_en: String,
    pub text_ru: String,
    pub text_en: String,
}

#[derive(Deserialize, Serialize, Clone, Debug)]
#[cfg_attr(feature = "sqlx", derive(sqlx::FromRow))]
pub struct ContestPost {
    pub id: i64,
    pub owner_id: i64,
    pub owner_login: String,
    pub contest_id: i64,
    pub title_ru: String,
    pub title_en: String,
    pub text_ru: String,
    pub text_en: String,
    pub created_at: DateTime<Utc>,
}

#[derive(Deserialize, Serialize, Clone, Debug)]
pub enum ContestsEvent {
    NewPost(i64),
    PostUpdated(i64),
    PostDeleted(i64),
    NewContest(i64),
    ContestUpdated(i64),
    ContestDeleted(i64),
    NewProblem(i64),
    ProblemUpdated(i64),
    ProblemDeleted(i64),
    NewProblemQuestion(i64),
    ProblemQuestionDeleted(i64),
    ProblemQuestionAnswered(i64),
    NewSubmission(i64),
    SubmissionUpdated(i64),
}
