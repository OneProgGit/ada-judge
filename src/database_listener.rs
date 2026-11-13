use std::{env, time::Duration};

use crate::app_state::AppState;
use aj_models::contests::ContestsEvent;
use sqlx::{error::BoxDynError, postgres::PgListener};

pub async fn listen_submissions_verdict_changed(state: AppState) -> Result<(), BoxDynError> {
    let mut backoff = Duration::from_secs(1);
    let max_backoff = Duration::from_secs(
        env::var("POSTGRES_MAX_BACKOFF").map_or(30, |value| value.parse().unwrap_or(30)),
    );

    loop {
        match listen_once(&state, &mut backoff).await {
            Ok(()) => unreachable!("listener loop never returns Ok"),
            Err(e) => {
                tracing::error!(%e, ?backoff, "listener failed, retrying");
            }
        }

        tokio::time::sleep(backoff).await;
        backoff = (backoff * 2).min(max_backoff);
    }
}

async fn listen_once(state: &AppState, backoff: &mut Duration) -> Result<(), BoxDynError> {
    let mut listener = PgListener::connect_with(&state.db).await?;
    listener.listen("submission_verdict_changed").await?;

    *backoff = Duration::from_secs(1);

    loop {
        let notification = listener.recv().await?;

        tracing::info!(
            payload = notification.payload(),
            "got PostgreSQL notification"
        );

        if let Err(e) = handle_notification(state, notification.payload()).await {
            tracing::error!(%e, payload = notification.payload(), "failed to handle PostgreSQL notification");
        }
    }
}

async fn handle_notification(state: &AppState, payload: &str) -> Result<(), BoxDynError> {
    let submission_id: i64 = payload.parse().map_err(|e| {
        tracing::error!(%e, "failed to parse submission id");
        e
    })?;

    let submission = database::submissions::get_submission(&state.db, submission_id).await?;
    let problem = database::problems::get_problem(&state.db, submission.problem_id).await?;

    state
        .contests_subs
        .get(&Some(problem.contest_id))
        .map(|tx| tx.send(ContestsEvent::SubmissionUpdated(submission_id)));

    Ok(())
}
