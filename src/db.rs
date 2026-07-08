//! Data access. Runtime `query_as` (not the compile-time macro) so `cargo build`
//! does not require a live database. Money columns are `NUMERIC` decoded to
//! `rust_decimal::Decimal` (SDD rule #1). Every business query filters by
//! `project_id` (SDD rule #7).

use sqlx::PgPool;
use uuid::Uuid;

use crate::domain::models::{
    Account, Budget, Category, Investment, Member, Project, ProjectCard, Tx,
};

/// The role a user holds in a project, if any (owner/editor/viewer).
pub async fn member_role(
    pool: &PgPool,
    project_id: Uuid,
    user_id: Uuid,
) -> Result<Option<String>, sqlx::Error> {
    sqlx::query_scalar("SELECT role FROM project_members WHERE project_id = $1 AND user_id = $2")
        .bind(project_id)
        .bind(user_id)
        .fetch_optional(pool)
        .await
}

pub async fn project_by_id(pool: &PgPool, id: Uuid) -> Result<Project, sqlx::Error> {
    sqlx::query_as::<_, Project>(
        "SELECT id, name, icon, color, currency, balance FROM projects WHERE id = $1",
    )
    .bind(id)
    .fetch_one(pool)
    .await
}

/// Default categories seeded into every new project so quick-add works.
const DEFAULT_CATS: &[(&str, &str, &str, &str, &str)] = &[
    ("mercado", "Mercado", "🛒", "var(--c-blue)", "expense"),
    (
        "restaurant",
        "Restaurantes",
        "🍽",
        "var(--c-amber)",
        "expense",
    ),
    (
        "transporte",
        "Transporte",
        "🚗",
        "var(--c-violet)",
        "expense",
    ),
    ("hogar", "Hogar", "🏠", "var(--c-teal)", "expense"),
    ("ocio", "Ocio", "🎬", "var(--c-pink)", "expense"),
    ("salud", "Salud", "💊", "var(--c-red)", "expense"),
    ("servicios", "Servicios", "💡", "var(--c-lime)", "expense"),
    ("ingreso", "Nómina", "💸", "var(--pos)", "income"),
];

/// Create a project owned by `owner_id`, with default categories and a cash
/// account so the app is usable immediately. Returns the new project id.
pub async fn create_project(
    pool: &PgPool,
    owner_id: Uuid,
    name: &str,
    icon: &str,
    color: &str,
    currency: &str,
) -> Result<Uuid, sqlx::Error> {
    let mut txn = pool.begin().await?;

    let id: Uuid = sqlx::query_scalar(
        "INSERT INTO projects (name, icon, color, currency, balance, spent, budget, role, delta, delta_good, spark, sort)
         VALUES ($1, $2, $3, $4, 0, 0, 0, 'owner', '', TRUE, '[]',
                 (SELECT COALESCE(max(sort), 0) + 1 FROM projects))
         RETURNING id",
    )
    .bind(name)
    .bind(icon)
    .bind(color)
    .bind(currency)
    .fetch_one(&mut *txn)
    .await?;

    sqlx::query("INSERT INTO project_members (project_id, user_id, role) VALUES ($1, $2, 'owner')")
        .bind(id)
        .bind(owner_id)
        .execute(&mut *txn)
        .await?;

    for (key, cname, cicon, ccolor, kind) in DEFAULT_CATS {
        sqlx::query(
            "INSERT INTO categories (project_id, key, name, icon, color, kind) VALUES ($1,$2,$3,$4,$5,$6)",
        )
        .bind(id)
        .bind(key)
        .bind(cname)
        .bind(cicon)
        .bind(ccolor)
        .bind(kind)
        .execute(&mut *txn)
        .await?;
    }

    sqlx::query(
        "INSERT INTO accounts (project_id, name, kind, icon, balance, sort) VALUES ($1,'Efectivo','cash','👛',0,0)",
    )
    .bind(id)
    .execute(&mut *txn)
    .await?;

    txn.commit().await?;
    Ok(id)
}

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
         ORDER BY occurred_at DESC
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
         ORDER BY occurred_at DESC",
    )
    .bind(project_id)
    .fetch_all(pool)
    .await
}

/// Insert an expense/income and write the signed amount through to the account
/// and project balances, atomically. Amount is signed (negative = expense). The
/// account must belong to the project — returns false if not.
#[allow(clippy::too_many_arguments)]
pub async fn create_transaction(
    pool: &PgPool,
    project_id: Uuid,
    user_id: Uuid,
    cat: &str,
    descr: &str,
    account_id: Uuid,
    amount: rust_decimal::Decimal,
) -> Result<bool, sqlx::Error> {
    let mut txn = pool.begin().await?;

    let res = sqlx::query(
        "INSERT INTO transactions (project_id, cat, descr, account_id, who, amount, occurred_at, occurred_label, sort)
         SELECT $1, $2, $3, a.id, $5, $6, now(),
                'Hoy, ' || to_char(now() AT TIME ZONE 'America/Bogota', 'HH24:MI'), 0
         FROM accounts a
         WHERE a.id = $4 AND a.project_id = $1",
    )
    .bind(project_id)
    .bind(cat)
    .bind(descr)
    .bind(account_id)
    .bind(user_id)
    .bind(amount)
    .execute(&mut *txn)
    .await?;

    if res.rows_affected() == 0 {
        txn.rollback().await?;
        return Ok(false);
    }

    sqlx::query("UPDATE accounts SET balance = balance + $1 WHERE id = $2")
        .bind(amount)
        .bind(account_id)
        .execute(&mut *txn)
        .await?;
    sqlx::query("UPDATE projects SET balance = balance + $1 WHERE id = $2")
        .bind(amount)
        .bind(project_id)
        .execute(&mut *txn)
        .await?;

    txn.commit().await?;
    Ok(true)
}

/// Count of a project's transactions (for the header).
pub async fn tx_count(pool: &PgPool, project_id: Uuid) -> Result<i64, sqlx::Error> {
    sqlx::query_scalar(
        "SELECT count(*) FROM transactions WHERE project_id = $1 AND deleted_at IS NULL",
    )
    .bind(project_id)
    .fetch_one(pool)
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
