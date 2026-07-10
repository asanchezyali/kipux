//! Data access. Runtime `query_as` (not the compile-time macro) so `cargo build`
//! does not require a live database. Money columns are `NUMERIC` decoded to
//! `rust_decimal::Decimal` (SDD rule #1). Every business query filters by
//! `project_id` (SDD rule #7).

use sqlx::PgPool;
use uuid::Uuid;

use crate::domain::models::{
    Account, Budget, Category, Investment, Member, Project, ProjectCard, Receipt, ReceiptItem, Tx,
};
use crate::services::claude::ParsedReceipt;

/// Invite lookup result (with computed expiry/accepted flags).
#[derive(sqlx::FromRow)]
pub struct InviteInfo {
    pub project_id: Uuid,
    pub project_name: String,
    pub role: String,
    pub expired: bool,
    pub accepted: bool,
}

pub async fn create_invite(
    pool: &PgPool,
    project_id: Uuid,
    created_by: Uuid,
    role: &str,
    token: &str,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "INSERT INTO project_invites (project_id, role, token, expires_at, created_by)
         VALUES ($1, $2, $3, now() + interval '7 days', $4)",
    )
    .bind(project_id)
    .bind(role)
    .bind(token)
    .bind(created_by)
    .execute(pool)
    .await?;
    Ok(())
}

pub async fn invite_by_token(
    pool: &PgPool,
    token: &str,
) -> Result<Option<InviteInfo>, sqlx::Error> {
    sqlx::query_as::<_, InviteInfo>(
        "SELECT i.project_id, p.name AS project_name, i.role,
                (i.expires_at < now()) AS expired,
                (i.accepted_at IS NOT NULL) AS accepted
         FROM project_invites i JOIN projects p ON p.id = i.project_id
         WHERE i.token = $1",
    )
    .bind(token)
    .fetch_optional(pool)
    .await
}

/// Accept an invite: add/update membership with the invite's role. Returns the
/// project id on success, or None if the invite is invalid/expired/used.
pub async fn accept_invite(
    pool: &PgPool,
    token: &str,
    user_id: Uuid,
) -> Result<Option<Uuid>, sqlx::Error> {
    let mut txn = pool.begin().await?;
    let row: Option<(Uuid, String)> = sqlx::query_as(
        "SELECT project_id, role FROM project_invites
         WHERE token = $1 AND accepted_at IS NULL AND expires_at > now() FOR UPDATE",
    )
    .bind(token)
    .fetch_optional(&mut *txn)
    .await?;

    let Some((pid, role)) = row else {
        txn.rollback().await?;
        return Ok(None);
    };

    sqlx::query(
        "INSERT INTO project_members (project_id, user_id, role) VALUES ($1, $2, $3)
         ON CONFLICT (project_id, user_id) DO UPDATE SET role = EXCLUDED.role",
    )
    .bind(pid)
    .bind(user_id)
    .bind(&role)
    .execute(&mut *txn)
    .await?;
    sqlx::query("UPDATE project_invites SET accepted_at = now() WHERE token = $1")
        .bind(token)
        .execute(&mut *txn)
        .await?;

    txn.commit().await?;
    Ok(Some(pid))
}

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
        "SELECT key, name, icon, color, kind FROM categories WHERE project_id = $1 ORDER BY kind DESC, name",
    )
    .bind(project_id)
    .fetch_all(pool)
    .await
}

pub async fn create_account(
    pool: &PgPool,
    project_id: Uuid,
    name: &str,
    kind: &str,
    icon: &str,
    initial: rust_decimal::Decimal,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "INSERT INTO accounts (project_id, name, kind, icon, balance, sort)
         VALUES ($1, $2, $3, $4, $5, (SELECT COALESCE(max(sort), 0) + 1 FROM accounts WHERE project_id = $1))",
    )
    .bind(project_id)
    .bind(name)
    .bind(kind)
    .bind(icon)
    .bind(initial)
    .execute(pool)
    .await?;
    Ok(())
}

/// Delete an account — only if it has no transactions. Returns false otherwise.
pub async fn delete_account(
    pool: &PgPool,
    project_id: Uuid,
    account_id: Uuid,
) -> Result<bool, sqlx::Error> {
    let res = sqlx::query(
        "DELETE FROM accounts WHERE id = $1 AND project_id = $2
         AND NOT EXISTS (SELECT 1 FROM transactions WHERE account_id = $1)",
    )
    .bind(account_id)
    .bind(project_id)
    .execute(pool)
    .await?;
    Ok(res.rows_affected() > 0)
}

/// Create a category with a unique slug key derived from `name`.
pub async fn create_category(
    pool: &PgPool,
    project_id: Uuid,
    name: &str,
    icon: &str,
    color: &str,
    kind: &str,
) -> Result<(), sqlx::Error> {
    let base = slugify(name);
    let mut key = base.clone();
    let mut n = 2;
    while sqlx::query_scalar::<_, bool>(
        "SELECT EXISTS(SELECT 1 FROM categories WHERE project_id = $1 AND key = $2)",
    )
    .bind(project_id)
    .bind(&key)
    .fetch_one(pool)
    .await?
    {
        key = format!("{base}{n}");
        n += 1;
    }
    sqlx::query(
        "INSERT INTO categories (project_id, key, name, icon, color, kind) VALUES ($1,$2,$3,$4,$5,$6)",
    )
    .bind(project_id)
    .bind(&key)
    .bind(name)
    .bind(icon)
    .bind(color)
    .bind(kind)
    .execute(pool)
    .await?;
    Ok(())
}

/// Delete a category — only if unused by transactions. Returns false otherwise.
pub async fn delete_category(
    pool: &PgPool,
    project_id: Uuid,
    key: &str,
) -> Result<bool, sqlx::Error> {
    let res = sqlx::query(
        "DELETE FROM categories WHERE project_id = $1 AND key = $2
         AND NOT EXISTS (SELECT 1 FROM transactions WHERE project_id = $1 AND cat = $2)",
    )
    .bind(project_id)
    .bind(key)
    .execute(pool)
    .await?;
    Ok(res.rows_affected() > 0)
}

fn slugify(name: &str) -> String {
    let s: String = name
        .to_lowercase()
        .chars()
        .filter(|c| c.is_ascii_alphanumeric())
        .collect();
    if s.is_empty() {
        "cat".to_string()
    } else {
        s.chars().take(24).collect()
    }
}

pub async fn recent_transactions(
    pool: &PgPool,
    project_id: Uuid,
    limit: i64,
) -> Result<Vec<Tx>, sqlx::Error> {
    sqlx::query_as::<_, Tx>(
        "SELECT id, cat, descr, account_id, who, amount, occurred_label, flag, kind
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

/// Budgets with `spent` computed live from expense transactions per category.
pub async fn budgets(pool: &PgPool, project_id: Uuid) -> Result<Vec<Budget>, sqlx::Error> {
    sqlx::query_as::<_, Budget>(
        "SELECT b.cat, b.budget,
                COALESCE((SELECT sum(-t.amount) FROM transactions t
                          WHERE t.project_id = b.project_id AND t.cat = b.cat
                            AND t.kind = 'expense' AND t.deleted_at IS NULL), 0) AS spent
         FROM budgets b WHERE b.project_id = $1 ORDER BY b.sort",
    )
    .bind(project_id)
    .fetch_all(pool)
    .await
}

/// Create or update a budget amount for a category.
pub async fn upsert_budget(
    pool: &PgPool,
    project_id: Uuid,
    cat: &str,
    amount: rust_decimal::Decimal,
    period: &str,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "INSERT INTO budgets (project_id, cat, budget, spent, period, sort)
         VALUES ($1, $2, $3, 0, $4, (SELECT COALESCE(max(sort), 0) + 1 FROM budgets WHERE project_id = $1))
         ON CONFLICT (project_id, cat) DO UPDATE SET budget = EXCLUDED.budget, period = EXCLUDED.period",
    )
    .bind(project_id)
    .bind(cat)
    .bind(amount)
    .bind(period)
    .execute(pool)
    .await?;
    Ok(())
}

pub async fn delete_budget(pool: &PgPool, project_id: Uuid, cat: &str) -> Result<(), sqlx::Error> {
    sqlx::query("DELETE FROM budgets WHERE project_id = $1 AND cat = $2")
        .bind(project_id)
        .bind(cat)
        .execute(pool)
        .await?;
    Ok(())
}

/// All (non-deleted) transactions for a project, most recent first.
pub async fn all_transactions(pool: &PgPool, project_id: Uuid) -> Result<Vec<Tx>, sqlx::Error> {
    sqlx::query_as::<_, Tx>(
        "SELECT id, cat, descr, account_id, who, amount, occurred_label, flag, kind
         FROM transactions
         WHERE project_id = $1 AND deleted_at IS NULL
         ORDER BY occurred_at DESC",
    )
    .bind(project_id)
    .fetch_all(pool)
    .await
}

/// Expense total per category (all-time), highest first — for the dashboard donut.
pub async fn expense_by_category(
    pool: &PgPool,
    project_id: Uuid,
) -> Result<Vec<(String, rust_decimal::Decimal)>, sqlx::Error> {
    sqlx::query_as::<_, (String, rust_decimal::Decimal)>(
        "SELECT cat, sum(-amount) AS total FROM transactions
         WHERE project_id = $1 AND kind = 'expense' AND deleted_at IS NULL AND cat IS NOT NULL
         GROUP BY cat ORDER BY total DESC",
    )
    .bind(project_id)
    .fetch_all(pool)
    .await
}

/// Total income and total expense for a project (all-time).
pub async fn income_expense_totals(
    pool: &PgPool,
    project_id: Uuid,
) -> Result<(rust_decimal::Decimal, rust_decimal::Decimal), sqlx::Error> {
    sqlx::query_as::<_, (rust_decimal::Decimal, rust_decimal::Decimal)>(
        "SELECT COALESCE(sum(amount) FILTER (WHERE kind = 'income'), 0),
                COALESCE(sum(-amount) FILTER (WHERE kind = 'expense'), 0)
         FROM transactions WHERE project_id = $1 AND deleted_at IS NULL",
    )
    .bind(project_id)
    .fetch_one(pool)
    .await
}

/// Income/expense grouped by month (last 6 months), chronological.
/// Returns `(month_number, income, expense)`.
pub async fn monthly_trend(
    pool: &PgPool,
    project_id: Uuid,
) -> Result<Vec<(i32, rust_decimal::Decimal, rust_decimal::Decimal)>, sqlx::Error> {
    let mut rows = sqlx::query_as::<_, (i32, rust_decimal::Decimal, rust_decimal::Decimal)>(
        "SELECT (EXTRACT(MONTH FROM date_trunc('month', occurred_at)))::int AS mon,
                COALESCE(sum(amount) FILTER (WHERE kind = 'income'), 0) AS income,
                COALESCE(sum(-amount) FILTER (WHERE kind = 'expense'), 0) AS expense
         FROM transactions
         WHERE project_id = $1 AND deleted_at IS NULL AND kind IN ('income','expense')
         GROUP BY date_trunc('month', occurred_at)
         ORDER BY date_trunc('month', occurred_at) DESC
         LIMIT 6",
    )
    .bind(project_id)
    .fetch_all(pool)
    .await?;
    rows.reverse(); // chronological
    Ok(rows)
}

/// The most recently-occurring transaction of a project (for live SSE emit).
pub async fn latest_transaction(
    pool: &PgPool,
    project_id: Uuid,
) -> Result<Option<Tx>, sqlx::Error> {
    sqlx::query_as::<_, Tx>(
        "SELECT id, cat, descr, account_id, who, amount, occurred_label, flag, kind
         FROM transactions
         WHERE project_id = $1 AND deleted_at IS NULL
         ORDER BY occurred_at DESC LIMIT 1",
    )
    .bind(project_id)
    .fetch_optional(pool)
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
    kind: &str,
    flag: Option<&str>,
) -> Result<bool, sqlx::Error> {
    let mut txn = pool.begin().await?;

    let res = sqlx::query(
        "INSERT INTO transactions (project_id, cat, descr, account_id, who, amount, kind, flag, occurred_at, occurred_label, sort)
         SELECT $1, $2, $3, a.id, $5, $6, $7, $8, now(),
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
    .bind(kind)
    .bind(flag)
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

/// Record a transfer between two accounts of the same project. Moves `amount`
/// from → to (project balance unchanged). It is NOT an expense/income. Returns
/// false if the accounts are invalid, not in the project, or the same.
pub async fn create_transfer(
    pool: &PgPool,
    project_id: Uuid,
    user_id: Uuid,
    from_account: Uuid,
    to_account: Uuid,
    amount: rust_decimal::Decimal,
    descr: &str,
) -> Result<bool, sqlx::Error> {
    if from_account == to_account {
        return Ok(false);
    }
    // Both accounts must belong to the project.
    let ok: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM accounts WHERE project_id = $1 AND id IN ($2, $3)",
    )
    .bind(project_id)
    .bind(from_account)
    .bind(to_account)
    .fetch_one(pool)
    .await?;
    if ok != 2 {
        return Ok(false);
    }

    let mut txn = pool.begin().await?;
    // Transfer transaction row (kind=transfer, no category), on the source account.
    let tx_id: Uuid = sqlx::query_scalar(
        "INSERT INTO transactions (project_id, cat, descr, account_id, who, amount, kind, occurred_at, occurred_label, sort)
         VALUES ($1, NULL, $2, $3, $4, $5, 'transfer', now(),
                 'Hoy, ' || to_char(now() AT TIME ZONE 'America/Bogota', 'HH24:MI'), 0)
         RETURNING id",
    )
    .bind(project_id)
    .bind(descr)
    .bind(from_account)
    .bind(user_id)
    .bind(-amount)
    .fetch_one(&mut *txn)
    .await?;

    sqlx::query("INSERT INTO transfers (transaction_id, from_account_id, to_account_id) VALUES ($1, $2, $3)")
        .bind(tx_id)
        .bind(from_account)
        .bind(to_account)
        .execute(&mut *txn)
        .await?;

    // Move money; project total is unchanged.
    sqlx::query("UPDATE accounts SET balance = balance - $1 WHERE id = $2")
        .bind(amount)
        .bind(from_account)
        .execute(&mut *txn)
        .await?;
    sqlx::query("UPDATE accounts SET balance = balance + $1 WHERE id = $2")
        .bind(amount)
        .bind(to_account)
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

/// Projects the current user belongs to (global view / switcher). `spent` and
/// `budget` are computed live (expense transactions / the budgets table) — the
/// denormalized `projects.spent`/`projects.budget` columns are seed-only and
/// never move as transactions are recorded.
pub async fn projects_all(pool: &PgPool, user_id: Uuid) -> Result<Vec<ProjectCard>, sqlx::Error> {
    sqlx::query_as::<_, ProjectCard>(
        "SELECT p.id, p.name, p.icon, p.color, p.currency, p.balance,
                COALESCE((SELECT sum(-t.amount) FROM transactions t
                          WHERE t.project_id = p.id AND t.kind = 'expense'
                            AND t.deleted_at IS NULL), 0) AS spent,
                COALESCE((SELECT sum(b.budget) FROM budgets b
                          WHERE b.project_id = p.id), 0) AS budget,
                p.role, p.delta, p.delta_good, p.spark
         FROM projects p
         JOIN project_members pm ON pm.project_id = p.id
         WHERE pm.user_id = $1
         ORDER BY p.sort",
    )
    .bind(user_id)
    .fetch_all(pool)
    .await
}

/// Currency → COP-per-unit conversion rates (for cross-project aggregates).
pub async fn fx_rates(
    pool: &PgPool,
) -> Result<std::collections::HashMap<String, rust_decimal::Decimal>, sqlx::Error> {
    let rows: Vec<(String, rust_decimal::Decimal)> =
        sqlx::query_as("SELECT currency, rate_to_cop FROM fx_rates")
            .fetch_all(pool)
            .await?;
    Ok(rows.into_iter().collect())
}

/// All people across the account (for member stacks / counts).
pub async fn all_people(pool: &PgPool) -> Result<Vec<Member>, sqlx::Error> {
    sqlx::query_as::<_, Member>("SELECT id, name, initials, color, role FROM users ORDER BY name")
        .fetch_all(pool)
        .await
}

/// Persist a parsed receipt and its line items (one transaction). Returns the
/// new receipt id. `image_path` is the on-disk location of the uploaded photo.
pub async fn create_receipt(
    pool: &PgPool,
    project_id: Uuid,
    uploaded_by: Uuid,
    image_path: &str,
    parsed: &ParsedReceipt,
) -> Result<Uuid, sqlx::Error> {
    let mut txn = pool.begin().await?;

    let merchant = (!parsed.merchant.is_empty()).then_some(parsed.merchant.as_str());
    let label = (!parsed.date.is_empty()).then_some(parsed.date.as_str());
    let currency = (!parsed.currency.is_empty()).then_some(parsed.currency.as_str());

    let id: Uuid = sqlx::query_scalar(
        "INSERT INTO receipts (project_id, uploaded_by, image_path, merchant, occurred_label, currency, total, status)
         VALUES ($1, $2, $3, $4, $5, $6, $7, 'parsed') RETURNING id",
    )
    .bind(project_id)
    .bind(uploaded_by)
    .bind(image_path)
    .bind(merchant)
    .bind(label)
    .bind(currency)
    .bind(parsed.total)
    .fetch_one(&mut *txn)
    .await?;

    for (i, item) in parsed.items.iter().enumerate() {
        sqlx::query(
            "INSERT INTO receipt_items (receipt_id, description, qty, amount, sort) VALUES ($1,$2,$3,$4,$5)",
        )
        .bind(id)
        .bind(&item.description)
        .bind(item.qty)
        .bind(item.amount)
        .bind(i as i32)
        .execute(&mut *txn)
        .await?;
    }

    txn.commit().await?;
    Ok(id)
}

/// A receipt scoped to its project (for the review/confirm screens).
pub async fn receipt_by_id(
    pool: &PgPool,
    project_id: Uuid,
    id: Uuid,
) -> Result<Option<Receipt>, sqlx::Error> {
    sqlx::query_as::<_, Receipt>(
        "SELECT id, merchant, occurred_label, currency, total, status
         FROM receipts WHERE id = $1 AND project_id = $2",
    )
    .bind(id)
    .bind(project_id)
    .fetch_optional(pool)
    .await
}

pub async fn receipt_items(
    pool: &PgPool,
    receipt_id: Uuid,
) -> Result<Vec<ReceiptItem>, sqlx::Error> {
    sqlx::query_as::<_, ReceiptItem>(
        "SELECT id, description, qty, amount FROM receipt_items WHERE receipt_id = $1 ORDER BY sort",
    )
    .bind(receipt_id)
    .fetch_all(pool)
    .await
}

/// Outcome of confirming a receipt into transactions.
pub enum ConfirmOutcome {
    Ok {
        created: usize,
        total: rust_decimal::Decimal,
    },
    NotFound,
    AlreadyConfirmed,
    AccountInvalid,
}

/// Atomically create one expense transaction per item (flag='recibo'),
/// write the summed amount through to the account + project balances, and mark
/// the receipt confirmed — all in ONE DB transaction. On any failure nothing is
/// committed and the receipt stays 'parsed', so a retry can't duplicate rows.
/// `items` are `(descr, cat, positive_amount)`, already validated + ordered.
pub async fn confirm_receipt(
    pool: &PgPool,
    project_id: Uuid,
    receipt_id: Uuid,
    user_id: Uuid,
    account_id: Uuid,
    items: &[(String, String, rust_decimal::Decimal)],
) -> Result<ConfirmOutcome, sqlx::Error> {
    let mut txn = pool.begin().await?;

    // Lock the receipt row and require it still be pending.
    let status: Option<String> = sqlx::query_scalar(
        "SELECT status FROM receipts WHERE id = $1 AND project_id = $2 FOR UPDATE",
    )
    .bind(receipt_id)
    .bind(project_id)
    .fetch_optional(&mut *txn)
    .await?;
    match status.as_deref() {
        None => {
            txn.rollback().await?;
            return Ok(ConfirmOutcome::NotFound);
        }
        Some("parsed") => {}
        Some(_) => {
            txn.rollback().await?;
            return Ok(ConfirmOutcome::AlreadyConfirmed);
        }
    }

    // Account must belong to the project.
    let acc_ok: bool = sqlx::query_scalar(
        "SELECT EXISTS(SELECT 1 FROM accounts WHERE id = $1 AND project_id = $2)",
    )
    .bind(account_id)
    .bind(project_id)
    .fetch_one(&mut *txn)
    .await?;
    if !acc_ok {
        txn.rollback().await?;
        return Ok(ConfirmOutcome::AccountInvalid);
    }

    let mut total = rust_decimal::Decimal::ZERO;
    for (descr, cat, amount) in items {
        sqlx::query(
            "INSERT INTO transactions (project_id, cat, descr, account_id, who, amount, kind, flag, occurred_at, occurred_label, sort)
             VALUES ($1, $2, $3, $4, $5, $6, 'expense', 'recibo', now(),
                     'Hoy, ' || to_char(now() AT TIME ZONE 'America/Bogota', 'HH24:MI'), 0)",
        )
        .bind(project_id)
        .bind(cat)
        .bind(descr)
        .bind(account_id)
        .bind(user_id)
        .bind(-*amount) // expense → negative
        .execute(&mut *txn)
        .await?;
        total += *amount;
    }

    // Write the summed expense through to balances once.
    sqlx::query("UPDATE accounts SET balance = balance - $1 WHERE id = $2")
        .bind(total)
        .bind(account_id)
        .execute(&mut *txn)
        .await?;
    sqlx::query("UPDATE projects SET balance = balance - $1 WHERE id = $2")
        .bind(total)
        .bind(project_id)
        .execute(&mut *txn)
        .await?;
    sqlx::query("UPDATE receipts SET status = 'confirmed' WHERE id = $1")
        .bind(receipt_id)
        .execute(&mut *txn)
        .await?;

    txn.commit().await?;
    Ok(ConfirmOutcome::Ok {
        created: items.len(),
        total,
    })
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
