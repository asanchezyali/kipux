use axum::extract::State;
use maud::Markup;
use tower_sessions::Session;

use crate::access::resolve_project;
use crate::auth::AuthSession;
use crate::db;
use crate::error::AppError;
use crate::routes::auth::csrf_token;
use crate::state::AppState;
use crate::views::modals;

pub async fn quick_add(
    session: Session,
    auth: AuthSession,
    State(state): State<AppState>,
) -> Result<Markup, AppError> {
    let user = auth
        .user
        .ok_or_else(|| anyhow::anyhow!("unauthenticated"))?;
    let pool = &state.pool;
    let project = resolve_project(&session, pool, user.id).await?;
    let categories = db::categories(pool, project.id).await?;
    let accounts = db::accounts(pool, project.id).await?;
    let csrf = csrf_token(&session).await;
    Ok(modals::quick_add(&csrf, None, &categories, &accounts))
}

pub async fn new_project(session: Session) -> Markup {
    let csrf = csrf_token(&session).await;
    modals::new_project(&csrf, None, "")
}
