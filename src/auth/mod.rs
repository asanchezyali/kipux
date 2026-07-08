//! Authentication backend (axum-login + argon2 via password-auth).
//! Multi-tenancy: a session identifies a `User`; project queries are scoped to
//! that user's memberships (see `db`).

use axum_login::{AuthUser, AuthnBackend, UserId};
use password_auth::{generate_hash, verify_password};
use serde::Deserialize;
use sqlx::PgPool;
use uuid::Uuid;

/// The shared demo project new sign-ups join (collaborative-finance demo).
const DEMO_PROJECT: &str = "b0000000-0000-0000-0000-000000000001";

#[derive(Clone, sqlx::FromRow)]
pub struct User {
    pub id: Uuid,
    pub email: String,
    pub name: String,
    pub initials: String,
    pub color: String,
    pub password_hash: String,
}

// Never print the password hash.
impl std::fmt::Debug for User {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("User")
            .field("id", &self.id)
            .field("email", &self.email)
            .field("name", &self.name)
            .finish_non_exhaustive()
    }
}

impl AuthUser for User {
    type Id = Uuid;
    fn id(&self) -> Self::Id {
        self.id
    }
    fn session_auth_hash(&self) -> &[u8] {
        self.password_hash.as_bytes()
    }
}

#[derive(Clone, Deserialize)]
pub struct Credentials {
    pub email: String,
    pub password: String,
    #[serde(default)]
    pub next: Option<String>,
    #[serde(default)]
    pub csrf: String,
}

#[derive(Clone)]
pub struct Backend {
    pool: PgPool,
}

impl Backend {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

#[derive(Debug, thiserror::Error)]
pub enum AuthError {
    #[error(transparent)]
    Sqlx(#[from] sqlx::Error),
    #[error(transparent)]
    Join(#[from] tokio::task::JoinError),
}

impl AuthnBackend for Backend {
    type User = User;
    type Credentials = Credentials;
    type Error = AuthError;

    async fn authenticate(&self, creds: Credentials) -> Result<Option<User>, AuthError> {
        let user: Option<User> = sqlx::query_as(
            "SELECT id, email, name, initials, color, password_hash FROM users \
             WHERE lower(email) = lower($1) AND password_hash IS NOT NULL",
        )
        .bind(&creds.email)
        .fetch_optional(&self.pool)
        .await?;

        match user {
            Some(u) => {
                let hash = u.password_hash.clone();
                // argon2 verification is CPU-bound — keep it off the async runtime.
                let ok = tokio::task::spawn_blocking(move || {
                    verify_password(creds.password, &hash).is_ok()
                })
                .await?;
                Ok(ok.then_some(u))
            }
            None => Ok(None),
        }
    }

    async fn get_user(&self, id: &UserId<Self>) -> Result<Option<User>, AuthError> {
        let user = sqlx::query_as(
            "SELECT id, email, name, initials, color, password_hash FROM users \
             WHERE id = $1 AND password_hash IS NOT NULL",
        )
        .bind(id)
        .fetch_optional(&self.pool)
        .await?;
        Ok(user)
    }
}

pub type AuthSession = axum_login::AuthSession<Backend>;

/// Give any password-less seeded user the demo password ("finanzas").
pub async fn ensure_demo_passwords(pool: &PgPool) -> anyhow::Result<()> {
    let missing: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM users WHERE password_hash IS NULL AND email IS NOT NULL",
    )
    .fetch_one(pool)
    .await?;
    if missing == 0 {
        return Ok(());
    }
    let hash = tokio::task::spawn_blocking(|| generate_hash("finanzas")).await?;
    sqlx::query(
        "UPDATE users SET password_hash = $1 WHERE password_hash IS NULL AND email IS NOT NULL",
    )
    .bind(&hash)
    .execute(pool)
    .await?;
    tracing::info!("seeded demo passwords ('finanzas') for {missing} user(s)");
    Ok(())
}

/// Create a new account and join the shared demo project. Returns false if the
/// email is already registered.
pub async fn create_user(
    pool: &PgPool,
    name: &str,
    email: &str,
    password: &str,
) -> anyhow::Result<bool> {
    let exists: bool =
        sqlx::query_scalar("SELECT EXISTS(SELECT 1 FROM users WHERE lower(email) = lower($1))")
            .bind(email)
            .fetch_one(pool)
            .await?;
    if exists {
        return Ok(false);
    }

    let pw = password.to_owned();
    let hash = tokio::task::spawn_blocking(move || generate_hash(pw)).await?;
    let id = Uuid::new_v4();

    sqlx::query(
        "INSERT INTO users (id, name, initials, color, role, email, password_hash) \
         VALUES ($1, $2, $3, $4, 'viewer', $5, $6)",
    )
    .bind(id)
    .bind(name)
    .bind(initials_of(name))
    .bind(color_for(email))
    .bind(email)
    .bind(&hash)
    .execute(pool)
    .await?;

    sqlx::query(
        "INSERT INTO project_members (project_id, user_id, role) VALUES ($1, $2, 'editor') \
         ON CONFLICT DO NOTHING",
    )
    .bind(Uuid::parse_str(DEMO_PROJECT).unwrap())
    .bind(id)
    .execute(pool)
    .await?;

    Ok(true)
}

fn initials_of(name: &str) -> String {
    let mut it = name.split_whitespace();
    let first = it.next().and_then(|w| w.chars().next());
    let second = it.next().and_then(|w| w.chars().next());
    match (first, second) {
        (Some(a), Some(b)) => format!("{a}{b}").to_uppercase(),
        (Some(a), None) => a.to_uppercase().to_string(),
        _ => "?".to_string(),
    }
}

fn color_for(seed: &str) -> &'static str {
    const PALETTE: &[&str] = &[
        "var(--c-violet)",
        "var(--c-blue)",
        "var(--c-teal)",
        "var(--c-amber)",
        "var(--c-pink)",
        "var(--c-lime)",
    ];
    let sum: usize = seed.bytes().map(|b| b as usize).sum();
    PALETTE[sum % PALETTE.len()]
}
