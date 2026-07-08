use axum::body::Body;
use axum::extract::{Path, State};
use axum::http::HeaderValue;
use axum::response::{IntoResponse, Redirect, Response};
use axum::Form;
use serde::Deserialize;
use tower_sessions::Session;
use uuid::Uuid;

use crate::access;
use crate::auth::AuthSession;
use crate::db;
use crate::error::AppError;
use crate::routes::auth::csrf_token;
use crate::state::AppState;
use crate::views::modals;

fn hx_redirect(to: &'static str) -> Response {
    let mut r = Response::new(Body::empty());
    r.headers_mut()
        .insert("hx-redirect", HeaderValue::from_static(to));
    r
}

#[derive(Deserialize)]
pub struct NewProject {
    #[serde(default)]
    csrf: String,
    #[serde(default)]
    name: String,
    #[serde(default)]
    icon: String,
    #[serde(default)]
    color: String,
    #[serde(default)]
    currency: String,
}

pub async fn create(
    session: Session,
    auth: AuthSession,
    State(state): State<AppState>,
    Form(f): Form<NewProject>,
) -> Response {
    let Some(user) = auth.user else {
        return Redirect::to("/login").into_response();
    };
    let pool = &state.pool;
    let token = csrf_token(&session).await;
    let render_err = |msg: &str| modals::new_project(&token, Some(msg), &f.name).into_response();

    if f.csrf != token {
        return render_err("Tu sesión expiró, intenta de nuevo.");
    }
    let name = f.name.trim();
    if name.is_empty() {
        return render_err("Ponle un nombre al proyecto.");
    }
    let icon = non_empty(&f.icon, "🏠");
    let color = non_empty(&f.color, "var(--c-violet)");
    let currency = non_empty(&f.currency, "COP");

    match db::create_project(pool, user.id, name, icon, color, currency).await {
        Ok(id) => {
            access::set_active_project(&session, id).await;
            hx_redirect("/")
        }
        Err(_) => render_err("No se pudo crear el proyecto."),
    }
}

/// Switch the active project (member-only → 403 otherwise).
pub async fn select(
    session: Session,
    auth: AuthSession,
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
) -> Result<Redirect, AppError> {
    let user = auth.user.ok_or(AppError::Forbidden)?;
    access::require_member(&state.pool, id, user.id, "viewer").await?;
    access::set_active_project(&session, id).await;
    Ok(Redirect::to("/"))
}

fn non_empty<'a>(s: &'a str, default: &'a str) -> &'a str {
    let t = s.trim();
    if t.is_empty() {
        default
    } else {
        t
    }
}
