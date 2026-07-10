//! Shuttle deployment entry point. Built only with the `shuttle` feature, which
//! Shuttle enables automatically on deploy. Local development still uses
//! `cargo run` (`src/main.rs`); running this via `shuttle run` points at the
//! same docker-compose Postgres through `local_uri`.

#[shuttle_runtime::main]
async fn main(
    #[shuttle_shared_db::Postgres(local_uri = "postgres://kipux:kipux@localhost:5432/kipux")]
    pool: sqlx::PgPool,
    #[shuttle_runtime::Secrets] secrets: shuttle_runtime::SecretStore,
) -> shuttle_axum::ShuttleAxum {
    let anthropic_key = secrets
        .get("ANTHROPIC_API_KEY")
        .filter(|k| !k.trim().is_empty());

    // Secure cookies only in a real (HTTPS) deployment, not local `shuttle run`.
    let secure = std::env::var("SHUTTLE_ENV").as_deref() == Ok("deployment");

    let router = kipux::build_router(pool, anthropic_key, secure)
        .await
        .map_err(shuttle_runtime::Error::Custom)?;

    Ok(router.into())
}
