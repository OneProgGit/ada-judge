#![allow(clippy::result_large_err)]

use crate::{app_state::AppState, middleware::auth::Auth, tools::has_contest_started};
use axum::{
    extract::{Path, Request, State},
    http::StatusCode,
    middleware::Next,
    response::{IntoResponse, Response},
};

pub async fn ensure_contest_started_1(
    Path(contest_id): Path<i64>,
    State(state): State<AppState>,
    Auth(auth): Auth,
    req: Request,
    next: Next,
) -> Response {
    if !has_contest_started(&state.db, auth.id, contest_id, &auth.admin_level).await {
        return StatusCode::FORBIDDEN.into_response();
    }

    next.run(req).await
}

pub async fn ensure_contest_started_2(
    Path((contest_id, _)): Path<(i64, i64)>,
    State(state): State<AppState>,
    Auth(auth): Auth,
    req: Request,
    next: Next,
) -> Response {
    if !has_contest_started(&state.db, auth.id, contest_id, &auth.admin_level).await {
        return StatusCode::FORBIDDEN.into_response();
    }

    next.run(req).await
}
