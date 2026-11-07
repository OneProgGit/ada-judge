#![deny(clippy::all)]
#![deny(clippy::pedantic)]
#![deny(clippy::nursery)]
#![deny(warnings)]
#![forbid(unsafe_code)]

use crate::{
    api::{
        auth::{delete_my_account, login, register},
        contests::{
            contest_ws, contests_ws, create_contest, create_contest_post, delete_contest,
            delete_contest_post, get_all_contest_problems_questions, get_contest_by_id,
            get_contest_leaderboard, get_contest_leaderboard_include_unofficial,
            get_contest_post_by_id, get_contest_posts, get_contest_problems, get_contests,
            get_my_contest_problems_questions, get_my_contests, get_problem_by_id, update_contest,
            update_contest_post,
        },
        problems::{
            answer_problem_question, create_problem, create_problem_question, delete_problem,
            delete_problem_question, download_problem, get_my_problems, get_problem_by_id_admin,
            get_problem_question_by_id, get_problems, problems_ws, update_problem,
        },
        submissions::{
            download_submission, get_my_problem_submissions, get_problem_submissions,
            get_submission, retest_problem_submissions,
        },
        users::{
            delete_user_account, get_my_user_profile, get_private_user_profile,
            get_public_user_profile, get_users, my_user_ws, update_user_admin_level, user_ws,
            users_ws,
        },
    },
    database_listener::listen_submissions_verdict_changed,
    middleware::{
        auth::Auth,
        contests::{ensure_contest_finished, ensure_contest_started_1, ensure_contest_started_2},
        rights::{require_admin, require_owner},
    },
};
use ::tools::required_env;
use apalis_redis::RedisStorage;
use api::submissions::submit;
use app_state::AppState;
use axum::{
    Extension, Router,
    extract::DefaultBodyLimit,
    http::{Method, header},
    routing::{delete, get, patch, post},
};
use axum_governor::{GovernorConfigBuilder, GovernorLayer, Quota, SmartIp, nz};
use dashmap::DashMap;
use ipnet::IpNet;
use sqlx::postgres::PgPoolOptions;
use std::{env, net::SocketAddr, sync::Arc};
use tokio::{
    net::TcpListener,
    sync::{Mutex, broadcast},
};
use tower_http::{
    cors::{Any, CorsLayer},
    trace::TraceLayer,
};
use tracing_subscriber::{EnvFilter, layer::SubscriberExt, util::SubscriberInitExt};

mod api;
mod app_state;
mod checker_compiler;
mod crypt;
mod database_listener;
mod jwt;
mod middleware;
mod tools;

#[allow(clippy::too_many_lines)]
#[tokio::main]
async fn main() {
    tracing_subscriber::registry()
        .with(EnvFilter::from_env("LOG_LEVEL"))
        .with(tracing_subscriber::fmt::layer())
        .init();

    let log_level = env::var("LOG_LEVEL").unwrap_or_else(|_| "info".to_string());
    tracing::info!(%log_level, "starting ada-judge API");

    let postgres_url = required_env("DATABASE_URL");
    let pg_pool = match PgPoolOptions::new()
        .max_connections(10)
        .connect(&postgres_url)
        .await
    {
        Ok(pg_pool) => pg_pool,
        Err(error) => {
            tracing::error!(%error, "failed to connect to PostgreSQL");
            std::process::exit(1);
        }
    };

    if let Err(error) = sqlx::migrate!().run(&pg_pool).await {
        tracing::error!(%error, "failed to run database migrations");
        std::process::exit(1);
    }

    tracing::info!("connected to PostgreSQL");

    let redis_url = required_env("REDIS_URL");
    let redis_pool = match apalis_redis::connect(redis_url).await {
        Ok(redis_pool) => redis_pool,
        Err(error) => {
            tracing::error!(%error, "failed to connect to Redis");
            std::process::exit(1);
        }
    };

    let apalis_backend = RedisStorage::new(redis_pool);

    tracing::info!("connected to Redis");

    let state = AppState {
        db: pg_pool.clone(),
        apalis_backend: Arc::new(Mutex::new(apalis_backend.clone())),
        contests_subs: Arc::new(DashMap::new()),
        problems_subs: Arc::new(broadcast::channel(256).0),
        users_subs: Arc::new(DashMap::new()),
    };

    let cors = CorsLayer::new()
        .allow_origin(Any)
        .allow_methods([
            Method::GET,
            Method::POST,
            Method::OPTIONS,
            Method::DELETE,
            Method::PATCH,
        ])
        .allow_headers([header::CONTENT_TYPE, header::AUTHORIZATION]);

    let proxy: Vec<IpNet> = std::env::var("TRUSTED_PROXIES")
        .unwrap_or_default()
        .split(',')
        .filter(|s| !s.is_empty())
        .filter_map(|s| s.trim().parse().ok())
        .collect();

    let smart = SmartIp::default().with_trusted_proxies(proxy);

    let governor_config = GovernorConfigBuilder::default()
        .with_extractor(smart.clone())
        .expect_connect_info()
        .quota_default(Quota::requests_per_minute(nz!(40u32)))
        .finish()
        .expect("failed to build governor config");

    let contest_started_routes_1 = Router::new()
        .route("/contests/{contest_id}/problems", get(get_contest_problems))
        .route("/contests/{contest_id}/ws", get(contest_ws))
        .layer(axum::middleware::from_fn_with_state(
            state.clone(),
            ensure_contest_started_1,
        ))
        .layer(DefaultBodyLimit::max(5 * 1024 * 1024))
        .layer(GovernorLayer::new(governor_config));

    let governor_config = GovernorConfigBuilder::default()
        .with_extractor(smart.clone())
        .expect_connect_info()
        .quota_default(Quota::requests_per_minute(nz!(40u32)))
        .finish()
        .expect("failed to build governor config");

    let contest_started_routes_2 = Router::new()
        .route(
            "/contests/{contest_id}/problems/{problem_id}",
            get(get_problem_by_id),
        )
        .layer(axum::middleware::from_fn_with_state(
            state.clone(),
            ensure_contest_started_2,
        ))
        .layer(DefaultBodyLimit::max(5 * 1024 * 1024))
        .layer(GovernorLayer::new(governor_config));

    let governor_config = GovernorConfigBuilder::default()
        .with_extractor(smart.clone())
        .expect_connect_info()
        .quota_default(Quota::requests_per_minute(nz!(40u32)))
        .finish()
        .expect("failed to build governor config");

    let leaderboard_routes = Router::new()
        .route(
            "/contests/{contest_id}/leaderboard",
            get(get_contest_leaderboard),
        )
        .route(
            "/contests/{contest_id}/leaderboard/all",
            get(get_contest_leaderboard_include_unofficial),
        )
        .layer(axum::middleware::from_fn_with_state(
            state.clone(),
            ensure_contest_finished,
        ))
        .layer(DefaultBodyLimit::max(5 * 1024 * 1024))
        .layer(GovernorLayer::new(governor_config));

    let governor_config = GovernorConfigBuilder::default()
        .with_extractor(smart.clone())
        .expect_connect_info()
        .quota_default(Quota::requests_per_minute(nz!(40u32)))
        .finish()
        .expect("failed to build governor config");

    let admin_routes = Router::new()
        .route("/contests/new", post(create_contest))
        .route("/contests/{contest_id}/update", patch(update_contest))
        .route("/contests/{contest_id}/delete", delete(delete_contest))
        .route("/contests/my", get(get_my_contests))
        .route(
            "/problems/{problem_id}/submissions",
            get(get_problem_submissions),
        )
        .route(
            "/contests/{contest_id}/posts/new",
            post(create_contest_post),
        )
        .route(
            "/contests/posts/{post_id}/update",
            patch(update_contest_post),
        )
        .route(
            "/contests/posts/{post_id}/delete",
            delete(delete_contest_post),
        )
        .route("/problems/{problem_id}/delete", delete(delete_problem))
        .route("/problems/my", get(get_my_problems))
        .route("/problems/ws", get(problems_ws))
        .route("/problems/{problem_id}", get(get_problem_by_id_admin))
        .route(
            "/problems/{problem_id}/retest",
            post(retest_problem_submissions),
        )
        .route("/problems/{problem_id}/download", get(download_problem))
        .route(
            "/contests/{contest_id}/questions",
            get(get_all_contest_problems_questions),
        )
        .route(
            "/problems/questions/{question_id}/answer",
            patch(answer_problem_question),
        )
        .layer(axum::middleware::from_fn_with_state(
            state.clone(),
            require_admin,
        ))
        .layer(DefaultBodyLimit::max(5 * 1024 * 1024))
        .layer(GovernorLayer::new(governor_config));

    let governor_config = GovernorConfigBuilder::default()
        .with_extractor(smart.clone())
        .expect_connect_info()
        .quota_default(Quota::requests_per_minute(nz!(5u32)))
        .finish()
        .expect("failed to build governor config");

    let heavy_problem_routes = Router::new()
        .route("/contests/{contest_id}/problems/new", post(create_problem))
        .route("/problems/{problem_id}/update", patch(update_problem))
        .layer(axum::middleware::from_fn_with_state(
            state.clone(),
            require_admin,
        ))
        .layer(DefaultBodyLimit::max(1024 * 1024 * 1024))
        .layer(GovernorLayer::new(governor_config));

    let governor_config = GovernorConfigBuilder::default()
        .with_extractor(smart.clone())
        .expect_connect_info()
        .quota_default(Quota::requests_per_minute(nz!(40u32)))
        .finish()
        .expect("failed to build governor config");

    let owner_routes = Router::new()
        .route("/users", get(get_users))
        .route("/users/ws", get(users_ws))
        .route("/users/{user_id}/private", get(get_private_user_profile))
        .route(
            "/users/{user_id}/update_admin_level",
            patch(update_user_admin_level),
        )
        .route(
            "/users/{user_id}/delete_account",
            delete(delete_user_account),
        )
        .route("/problems", get(get_problems))
        .layer(axum::middleware::from_fn_with_state(
            state.clone(),
            require_owner,
        ))
        .layer(DefaultBodyLimit::max(5 * 1024 * 1024))
        .layer(GovernorLayer::new(governor_config));

    let governor_config = GovernorConfigBuilder::default()
        .with_extractor(smart.clone())
        .expect_connect_info()
        .quota_default(Quota::requests_per_hour(nz!(5u32)))
        .finish()
        .expect("failed to build governor config");

    let register_route = Router::new()
        .route("/register", post(register))
        .layer(GovernorLayer::new(governor_config));

    let governor_config = GovernorConfigBuilder::default()
        .with_extractor(smart)
        .expect_connect_info()
        .quota_default(Quota::requests_per_minute(nz!(40u32)))
        .finish()
        .expect("failed to build governor config");

    let default_routes = Router::new()
        .route("/login", post(login))
        .route(
            "/problems/{problem_id}/submissions/my",
            get(get_my_problem_submissions),
        )
        .route("/submissions/{submission_id}", get(get_submission))
        .route(
            "/submissions/{submission_id}/download",
            get(download_submission),
        )
        .route("/users/{user_id}", get(get_public_user_profile))
        .route("/users/{user_id}/ws", get(user_ws))
        .route("/users/me", get(get_my_user_profile))
        .route("/users/me/ws", get(my_user_ws))
        .route("/users/me/delete_account", delete(delete_my_account))
        .route("/contests", get(get_contests))
        .route("/contests/ws", get(contests_ws))
        .route("/contests/{contest_id}", get(get_contest_by_id))
        .route(
            "/contests/{contest_id}/problems/{problem_id}/submit",
            post(submit),
        )
        .route("/contests/{contest_id}/posts", get(get_contest_posts))
        .route("/contests/posts/{post_id}", get(get_contest_post_by_id))
        .route(
            "/problems/{problem_id}/questions/new",
            post(create_problem_question),
        )
        .route(
            "/problems/questions/{question_id}/delete",
            delete(delete_problem_question),
        )
        .route(
            "/contests/{contest_id}/questions/my",
            get(get_my_contest_problems_questions),
        )
        .route(
            "/problems/questions/{question_id}",
            get(get_problem_question_by_id),
        )
        .layer(DefaultBodyLimit::max(5 * 1024 * 1024))
        .layer(GovernorLayer::new(governor_config));

    let listener_state = state.clone();

    let app = Router::new()
        .merge(default_routes)
        .merge(register_route)
        .merge(contest_started_routes_1)
        .merge(contest_started_routes_2)
        .merge(leaderboard_routes)
        .merge(admin_routes)
        .merge(heavy_problem_routes)
        .merge(owner_routes)
        .layer(Extension(Auth))
        .layer(cors)
        .layer(TraceLayer::new_for_http())
        .with_state(state);

    tracing::info!("starting PostgreSQL listener");

    tokio::spawn(async move { listen_submissions_verdict_changed(listener_state).await });

    let listener = match TcpListener::bind("0.0.0.0:4444").await {
        Ok(listener) => listener,
        Err(error) => {
            tracing::error!(%error, "failed to bind TCP listener");
            std::process::exit(1);
        }
    };

    tracing::info!("API listening on 0.0.0.0:4444");

    if let Err(error) = axum::serve(
        listener,
        app.into_make_service_with_connect_info::<SocketAddr>(),
    )
    .await
    {
        tracing::error!(%error, "failed to serve application");
        std::process::exit(1);
    }
}
