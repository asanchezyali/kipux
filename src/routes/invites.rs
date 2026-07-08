use axum::extract::{Path, State};
use axum::http::HeaderMap;
use axum::response::{IntoResponse, Redirect, Response};
use axum::Form;
use maud::Markup;
use serde::Deserialize;
use tower_sessions::Session;
use uuid::Uuid;

use crate::access;
use crate::auth::AuthSession;
use crate::db;
use crate::error::AppError;
use crate::routes::auth::csrf_token;
use crate::state::AppState;
use crate::views::layout::base_public;
use crate::views::{modals, pages};

pub async fn modal(session: Session) -> Markup {
    let csrf = csrf_token(&session).await;
    modals::invite(&csrf, "editor", None)
}

#[derive(Deserialize)]
pub struct CreateInvite {
    #[serde(default)]
    csrf: String,
    #[serde(default)]
    role: String,
}

pub async fn create(
    session: Session,
    auth: AuthSession,
    State(state): State<AppState>,
    headers: HeaderMap,
    Form(f): Form<CreateInvite>,
) -> Result<Markup, AppError> {
    let user = auth.user.ok_or(AppError::Forbidden)?;
    let pool = &state.pool;
    let token_csrf = csrf_token(&session).await;
    let project = access::resolve_project(&session, pool, user.id).await?;
    // Only owners/editors can invite.
    access::require_member(pool, project.id, user.id, "editor").await?;

    if f.csrf != token_csrf {
        return Ok(modals::invite(&token_csrf, "editor", None));
    }
    let role = if f.role == "viewer" {
        "viewer"
    } else {
        "editor"
    };
    let token = Uuid::new_v4().to_string();
    db::create_invite(pool, project.id, user.id, role, &token).await?;

    let host = headers
        .get("host")
        .and_then(|h| h.to_str().ok())
        .unwrap_or("localhost:3000");
    let link = format!("http://{host}/invite/{token}");
    Ok(modals::invite(&token_csrf, role, Some(&link)))
}

pub async fn show(
    session: Session,
    auth: AuthSession,
    State(state): State<AppState>,
    Path(token): Path<String>,
) -> Result<Markup, AppError> {
    auth.user.ok_or(AppError::Forbidden)?;
    let csrf = csrf_token(&session).await;
    match db::invite_by_token(&state.pool, &token).await? {
        Some(info) if !info.expired && !info.accepted => Ok(base_public(
            "Invitación",
            pages::invite::accept_page(&info.project_name, &info.role, &token, &csrf),
        )),
        _ => Ok(base_public("Invitación", pages::invite::invalid_page())),
    }
}

#[derive(Deserialize)]
pub struct AcceptForm {
    #[serde(default)]
    csrf: String,
}

pub async fn accept(
    session: Session,
    auth: AuthSession,
    State(state): State<AppState>,
    Path(token): Path<String>,
    Form(f): Form<AcceptForm>,
) -> Result<Response, AppError> {
    let user = auth.user.ok_or(AppError::Forbidden)?;
    let csrf = csrf_token(&session).await;
    if f.csrf != csrf {
        return Ok(base_public("Invitación", pages::invite::invalid_page()).into_response());
    }
    match db::accept_invite(&state.pool, &token, user.id).await? {
        Some(pid) => {
            access::set_active_project(&session, pid).await;
            Ok(Redirect::to("/").into_response())
        }
        None => Ok(base_public("Invitación", pages::invite::invalid_page()).into_response()),
    }
}
