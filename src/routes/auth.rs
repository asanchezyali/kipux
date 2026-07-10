use axum::extract::{Query, State};
use axum::response::{IntoResponse, Redirect, Response};
use axum::Form;
use serde::Deserialize;
use tower_sessions::Session;

use crate::auth::{self, AuthSession, Credentials};
use crate::state::AppState;
use crate::views::layout::base_public;
use crate::views::pages::auth as auth_pages;

pub(crate) const CSRF_KEY: &str = "csrf";

/// Get-or-create a per-session CSRF token.
pub(crate) async fn csrf_token(session: &Session) -> String {
    if let Ok(Some(t)) = session.get::<String>(CSRF_KEY).await {
        return t;
    }
    let t = uuid::Uuid::new_v4().to_string();
    let _ = session.insert(CSRF_KEY, &t).await;
    t
}

#[derive(Deserialize)]
pub struct NextQuery {
    next: Option<String>,
}

/// Only honor a same-origin relative `next` (a single leading '/'); anything
/// else (absolute URL, `//host`, `/\host`) falls back to `/` — avoids an
/// open redirect after login.
fn safe_next(next: Option<&str>) -> &str {
    match next {
        Some(n) if n.starts_with('/') && !n.starts_with("//") && !n.starts_with("/\\") => n,
        _ => "/",
    }
}

pub async fn login_form(
    session: Session,
    auth: AuthSession,
    Query(q): Query<NextQuery>,
) -> Response {
    if auth.user.is_some() {
        return Redirect::to("/").into_response();
    }
    let token = csrf_token(&session).await;
    base_public(
        "Iniciar sesión",
        auth_pages::login_page(&token, None, q.next.as_deref(), ""),
    )
    .into_response()
}

pub async fn login(
    session: Session,
    mut auth: AuthSession,
    Form(creds): Form<Credentials>,
) -> Response {
    let token = csrf_token(&session).await;
    let email = creds.email.clone();
    let next = creds.next.clone();

    let err = |msg: &str| {
        base_public(
            "Iniciar sesión",
            auth_pages::login_page(&token, Some(msg), next.as_deref(), &email),
        )
        .into_response()
    };

    if creds.csrf != token {
        return err("Tu sesión expiró, intenta de nuevo.");
    }

    match auth.authenticate(creds).await {
        Ok(Some(user)) => {
            if auth.login(&user).await.is_err() {
                return err("No se pudo iniciar sesión.");
            }
            Redirect::to(safe_next(next.as_deref())).into_response()
        }
        Ok(None) => err("Correo o contraseña incorrectos."),
        Err(_) => err("Error del servidor, intenta más tarde."),
    }
}

#[derive(Deserialize)]
pub struct SignupForm {
    name: String,
    email: String,
    password: String,
    #[serde(default)]
    csrf: String,
}

pub async fn signup_form(session: Session, auth: AuthSession) -> Response {
    if auth.user.is_some() {
        return Redirect::to("/").into_response();
    }
    let token = csrf_token(&session).await;
    base_public(
        "Crear cuenta",
        auth_pages::signup_page(&token, None, "", ""),
    )
    .into_response()
}

pub async fn signup(
    session: Session,
    State(state): State<AppState>,
    mut auth: AuthSession,
    Form(form): Form<SignupForm>,
) -> Response {
    let token = csrf_token(&session).await;
    let err = |msg: &str| {
        base_public(
            "Crear cuenta",
            auth_pages::signup_page(&token, Some(msg), &form.name, &form.email),
        )
        .into_response()
    };

    if form.csrf != token {
        return err("Tu sesión expiró, intenta de nuevo.");
    }
    if form.name.trim().is_empty() || form.email.trim().is_empty() || form.password.len() < 6 {
        return err("Revisa los campos: la contraseña debe tener al menos 6 caracteres.");
    }

    match auth::create_user(
        &state.pool,
        form.name.trim(),
        form.email.trim(),
        &form.password,
    )
    .await
    {
        Ok(true) => {
            let creds = Credentials {
                email: form.email.trim().to_string(),
                password: form.password.clone(),
                next: None,
                csrf: token.clone(),
            };
            if let Ok(Some(user)) = auth.authenticate(creds).await {
                let _ = auth.login(&user).await;
            }
            Redirect::to("/").into_response()
        }
        Ok(false) => err("Ese correo ya está registrado."),
        Err(_) => err("No se pudo crear la cuenta, intenta más tarde."),
    }
}

pub async fn logout(mut auth: AuthSession) -> Response {
    let _ = auth.logout().await;
    Redirect::to("/login").into_response()
}
