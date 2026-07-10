// Some model fields and helper components are seeded now but first consumed by
// later screens (Transactions, Budgets, …). Keep them without dead-code noise.
#![allow(dead_code)]

mod access;
mod auth;
mod db;
mod domain;
mod error;
mod routes;
mod services;
mod sse;
mod state;
#[cfg(test)]
mod tests;
mod views;

use anyhow::Context;
use axum_login::AuthManagerLayerBuilder;
use sqlx::postgres::PgPoolOptions;
use tower_sessions::cookie::SameSite;
use tower_sessions::{Expiry, SessionManagerLayer};
use tower_sessions_sqlx_store::PostgresStore;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    dotenvy::dotenv().ok();
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "info,kipux=debug".into()),
        )
        .init();

    let database_url = std::env::var("DATABASE_URL").context("DATABASE_URL not set")?;
    let pool = PgPoolOptions::new()
        .max_connections(5)
        .connect(&database_url)
        .await
        .context("connecting to Postgres")?;

    sqlx::migrate!("./migrations")
        .run(&pool)
        .await
        .context("running migrations")?;

    auth::ensure_demo_passwords(&pool).await?;

    // Postgres-backed sessions (survive restarts) + axum-login auth layer.
    let session_store = PostgresStore::new(pool.clone());
    session_store
        .migrate()
        .await
        .context("migrating session store")?;
    let session_layer = SessionManagerLayer::new(session_store)
        .with_secure(false)
        .with_same_site(SameSite::Lax)
        .with_expiry(Expiry::OnInactivity(time::Duration::days(7)));
    let backend = auth::Backend::new(pool.clone());
    let auth_layer = AuthManagerLayerBuilder::new(backend, session_layer).build();

    let (events, _rx) = tokio::sync::broadcast::channel(256);
    let claude = services::claude::Client::from_env();
    let app = routes::router(
        state::AppState {
            pool,
            events,
            claude,
        },
        auth_layer,
    );

    let port: u16 = std::env::var("PORT")
        .ok()
        .and_then(|p| p.parse().ok())
        .unwrap_or(3000);
    let addr = std::net::SocketAddr::from(([0, 0, 0, 0], port));
    tracing::info!("listening on http://{addr}");

    let listener = tokio::net::TcpListener::bind(addr).await?;
    axum::serve(listener, app).await?;
    Ok(())
}
