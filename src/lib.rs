// Some model fields and helper components are seeded now but first consumed by
// later screens. Keep them without dead-code noise.
#![allow(dead_code)]

pub mod access;
pub mod auth;
pub mod db;
pub mod domain;
pub mod error;
pub mod routes;
pub mod services;
pub mod sse;
pub mod state;
pub mod views;

#[cfg(test)]
mod tests;

use anyhow::Context;
use axum::Router;
use axum_login::AuthManagerLayerBuilder;
use sqlx::PgPool;
use tower_sessions::cookie::SameSite;
use tower_sessions::{Expiry, SessionManagerLayer};
use tower_sessions_sqlx_store::PostgresStore;

use crate::auth::Backend;
use crate::state::AppState;

/// Build the fully-configured application router from a live pool and an
/// optional Claude API key. Runs migrations, seeds demo passwords, sets up
/// Postgres-backed sessions + argon2 auth, and wires the routes. Shared by the
/// local (`cargo run`) and Shuttle binaries.
///
/// `secure_cookies` should be true only behind HTTPS (a real deployment) — a
/// secure cookie is never sent over plain HTTP, which would break local login.
pub async fn build_router(
    pool: PgPool,
    anthropic_key: Option<String>,
    secure_cookies: bool,
) -> anyhow::Result<Router> {
    sqlx::migrate!("./migrations")
        .run(&pool)
        .await
        .context("running migrations")?;

    auth::ensure_demo_passwords(&pool).await?;

    // Postgres-backed sessions (survive restarts).
    let session_store = PostgresStore::new(pool.clone());
    session_store
        .migrate()
        .await
        .context("migrating session store")?;
    let session_layer = SessionManagerLayer::new(session_store)
        .with_secure(secure_cookies)
        .with_same_site(SameSite::Lax)
        .with_expiry(Expiry::OnInactivity(time::Duration::days(7)));

    let backend = Backend::new(pool.clone());
    let auth_layer = AuthManagerLayerBuilder::new(backend, session_layer).build();

    let (events, _rx) = tokio::sync::broadcast::channel(256);
    let claude = services::claude::Client::from_key(anthropic_key);

    Ok(routes::router(
        AppState {
            pool,
            events,
            claude,
        },
        auth_layer,
    ))
}
