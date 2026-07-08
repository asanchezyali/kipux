use axum::extract::State;
use maud::Markup;

use crate::auth::AuthSession;
use crate::db;
use crate::error::AppError;
use crate::state::AppState;
use crate::views::modals;

pub async fn quick_add(
    auth: AuthSession,
    State(state): State<AppState>,
) -> Result<Markup, AppError> {
    let user = auth
        .user
        .ok_or_else(|| anyhow::anyhow!("unauthenticated"))?;
    let pool = &state.pool;
    let project = db::default_project(pool, user.id).await?;
    let categories = db::categories(pool, project.id).await?;
    let accounts = db::accounts(pool, project.id).await?;
    Ok(modals::quick_add(&categories, &accounts))
}

pub async fn new_project() -> Markup {
    modals::new_project()
}
