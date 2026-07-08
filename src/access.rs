//! Multi-tenancy guards (SDD §6 rule #7): membership checks and active-project
//! resolution from the session.

use sqlx::PgPool;
use tower_sessions::Session;
use uuid::Uuid;

use crate::db;
use crate::domain::models::Project;
use crate::error::AppError;

pub const SESSION_PROJECT: &str = "project";

fn rank(role: &str) -> u8 {
    match role {
        "owner" => 3,
        "editor" => 2,
        "viewer" => 1,
        _ => 0,
    }
}

/// Ensure `user_id` is a member of `project_id` with at least `min_role`.
/// Returns the user's role, or `AppError::Forbidden` (403).
pub async fn require_member(
    pool: &PgPool,
    project_id: Uuid,
    user_id: Uuid,
    min_role: &str,
) -> Result<String, AppError> {
    match db::member_role(pool, project_id, user_id).await? {
        Some(role) if rank(&role) >= rank(min_role) => Ok(role),
        _ => Err(AppError::Forbidden),
    }
}

/// The active project: the one selected in the session (if the user still
/// belongs to it), otherwise their default membership.
pub async fn resolve_project(
    session: &Session,
    pool: &PgPool,
    user_id: Uuid,
) -> Result<Project, AppError> {
    if let Ok(Some(pid)) = session.get::<Uuid>(SESSION_PROJECT).await {
        if db::member_role(pool, pid, user_id).await?.is_some() {
            return Ok(db::project_by_id(pool, pid).await?);
        }
    }
    Ok(db::default_project(pool, user_id).await?)
}

pub async fn set_active_project(session: &Session, project_id: Uuid) {
    let _ = session.insert(SESSION_PROJECT, project_id).await;
}
