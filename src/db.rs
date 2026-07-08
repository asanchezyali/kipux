//! Data access. Runtime `query_as` (not the compile-time macro) so `cargo build`
//! does not require a live database. Money columns are `NUMERIC` decoded to
//! `rust_decimal::Decimal` (SDD rule #1). Every business query filters by
//! `project_id` (SDD rule #7).

use sqlx::PgPool;
use uuid::Uuid;

use crate::domain::models::{
    Account, Budget, Category, Investment, Member, Project, ProjectCard, Tx,
};

/// The current user's default project (first of their memberships, by name).
pub async fn default_project(pool: &PgPool, user_id: Uuid) -> Result<Project, sqlx::Error> {
    sqlx::query_as::<_, Project>(
        "SELECT p.id, p.name, p.icon, p.color, p.currency, p.balance
         FROM projects p
         JOIN project_members pm ON pm.project_id = p.id
         WHERE pm.user_id = $1
         ORDER BY p.name LIMIT 1",
    )
    .bind(user_id)
    .fetch_one(pool)
    .await
}

pub async fn members(pool: &PgPool, project_id: Uuid) -> Result<Vec<Member>, sqlx::Error> {
    sqlx::query_as::<_, Member>(
        "SELECT u.id, u.name, u.initials, u.color, pm.role
         FROM users u
         JOIN project_members pm ON pm.user_id = u.id
         WHERE pm.project_id = $1
         ORDER BY CASE pm.role WHEN 'owner' THEN 0 WHEN 'editor' THEN 1 ELSE 2 END, u.name",
    )
    .bind(project_id)
    .fetch_all(pool)
    .await
}

pub async fn accounts(pool: &PgPool, project_id: Uuid) -> Result<Vec<Account>, sqlx::Error> {
    sqlx::query_as::<_, Account>(
        "SELECT id, name, kind, icon, balance FROM accounts WHERE project_id = $1 ORDER BY sort",
    )
    .bind(project_id)
    .fetch_all(pool)
    .await
}

pub async fn categories(pool: &PgPool, project_id: Uuid) -> Result<Vec<Category>, sqlx::Error> {
    sqlx::query_as::<_, Category>(
        "SELECT key, name, icon, color, kind FROM categories WHERE project_id = $1",
    )
    .bind(project_id)
    .fetch_all(pool)
    .await
}

pub async fn recent_transactions(
    pool: &PgPool,
    project_id: Uuid,
    limit: i64,
) -> Result<Vec<Tx>, sqlx::Error> {
    sqlx::query_as::<_, Tx>(
        "SELECT id, cat, descr, account_id, who, amount, occurred_label, flag
         FROM transactions
         WHERE project_id = $1 AND deleted_at IS NULL
         ORDER BY sort
         LIMIT $2",
    )
    .bind(project_id)
    .bind(limit)
    .fetch_all(pool)
    .await
}

pub async fn budgets(pool: &PgPool, project_id: Uuid) -> Result<Vec<Budget>, sqlx::Error> {
    sqlx::query_as::<_, Budget>(
        "SELECT cat, budget, spent FROM budgets WHERE project_id = $1 ORDER BY sort",
    )
    .bind(project_id)
    .fetch_all(pool)
    .await
}

/// All (non-deleted) transactions for a project, most recent first.
pub async fn all_transactions(pool: &PgPool, project_id: Uuid) -> Result<Vec<Tx>, sqlx::Error> {
    sqlx::query_as::<_, Tx>(
        "SELECT id, cat, descr, account_id, who, amount, occurred_label, flag
         FROM transactions
         WHERE project_id = $1 AND deleted_at IS NULL
         ORDER BY sort",
    )
    .bind(project_id)
    .fetch_all(pool)
    .await
}

/// Projects the current user belongs to (global view / switcher).
pub async fn projects_all(pool: &PgPool, user_id: Uuid) -> Result<Vec<ProjectCard>, sqlx::Error> {
    sqlx::query_as::<_, ProjectCard>(
        "SELECT p.id, p.name, p.icon, p.color, p.currency, p.balance, p.spent, p.budget, p.role, p.delta, p.delta_good, p.spark
         FROM projects p
         JOIN project_members pm ON pm.project_id = p.id
         WHERE pm.user_id = $1
         ORDER BY p.sort",
    )
    .bind(user_id)
    .fetch_all(pool)
    .await
}

/// All people across the account (for member stacks / counts).
pub async fn all_people(pool: &PgPool) -> Result<Vec<Member>, sqlx::Error> {
    sqlx::query_as::<_, Member>("SELECT id, name, initials, color, role FROM users ORDER BY name")
        .fetch_all(pool)
        .await
}

pub async fn investments(pool: &PgPool, project_id: Uuid) -> Result<Vec<Investment>, sqlx::Error> {
    sqlx::query_as::<_, Investment>(
        "SELECT id, name, asset_type, icon, platform, basis, value, src, flows
         FROM investments WHERE project_id = $1 ORDER BY sort",
    )
    .bind(project_id)
    .fetch_all(pool)
    .await
}
