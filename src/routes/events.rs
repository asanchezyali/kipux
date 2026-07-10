use std::convert::Infallible;

use axum::extract::State;
use axum::response::sse::{Event as SseEvent, KeepAlive, Sse};
use tokio_stream::wrappers::BroadcastStream;
use tokio_stream::{Stream, StreamExt};
use tower_sessions::Session;

use crate::access::resolve_project;
use crate::auth::AuthSession;
use crate::error::AppError;
use crate::state::AppState;

/// SSE stream of events for the viewer's active project (membership-checked).
pub async fn stream(
    session: Session,
    auth: AuthSession,
    State(state): State<AppState>,
) -> Result<Sse<impl Stream<Item = Result<SseEvent, Infallible>>>, AppError> {
    let user = auth.user.ok_or(AppError::Forbidden)?;
    let project = resolve_project(&session, &state.pool, user.id).await?;
    let pid = project.id;

    let rx = state.events.subscribe();
    let stream = BroadcastStream::new(rx).filter_map(move |msg| match msg {
        Ok(ev) if ev.project_id == pid => {
            Some(Ok(SseEvent::default().event(ev.name).data(ev.data)))
        }
        _ => None,
    });

    Ok(Sse::new(stream).keep_alive(KeepAlive::default()))
}
