use axum::extract::{Path, Query, State};
use axum::response::Redirect;
use axum::Form;
use maud::Markup;
use rust_decimal::Decimal;
use serde::Deserialize;
use tower_sessions::Session;

use crate::access::{require_member, resolve_project};
use crate::auth::AuthSession;
use crate::db;
use crate::error::AppError;
use crate::routes::auth::csrf_token;
use crate::state::AppState;
use crate::views::layout::{base, Shell};
use crate::views::pages;

#[derive(Deserialize)]
pub struct ErrQuery {
    #[serde(default)]
    err: Option<String>,
}

fn err_message(err: &Option<String>) -> Option<&'static str> {
    match err.as_deref() {
        Some("uso") => Some("No se puede eliminar: tiene movimientos asociados."),
        Some("csrf") => Some("Tu sesión expiró, intenta de nuevo."),
        _ => None,
    }
}

fn parse_amount(s: &str) -> Decimal {
    let digits: String = s.chars().filter(|c| c.is_ascii_digit()).collect();
    digits
        .parse::<i64>()
        .map(Decimal::from)
        .unwrap_or(Decimal::ZERO)
}

async fn can_edit(pool: &sqlx::PgPool, project_id: uuid::Uuid, user_id: uuid::Uuid) -> bool {
    matches!(
        db::member_role(pool, project_id, user_id)
            .await
            .ok()
            .flatten()
            .as_deref(),
        Some("owner") | Some("editor")
    )
}

// ---- Accounts ----

pub async fn accounts(
    session: Session,
    auth: AuthSession,
    State(state): State<AppState>,
    Query(q): Query<ErrQuery>,
) -> Result<Markup, AppError> {
    let user = auth.user.ok_or(AppError::Forbidden)?;
    let pool = &state.pool;
    let project = resolve_project(&session, pool, user.id).await?;
    let accounts = db::accounts(pool, project.id).await?;
    let members = db::members(pool, project.id).await?;
    let projects = db::projects_all(pool, user.id).await?;
    let csrf = csrf_token(&session).await;
    let editable = can_edit(pool, project.id, user.id).await;

    let content = pages::manage::accounts_page(&csrf, &accounts, editable, err_message(&q.err));
    Ok(base(
        "Cuentas",
        Shell {
            project: &project,
            members: &members,
            projects: &projects,
            user_name: &user.name,
            active: "accounts",
        },
        content,
    ))
}

#[derive(Deserialize)]
pub struct NewAccount {
    #[serde(default)]
    csrf: String,
    #[serde(default)]
    name: String,
    #[serde(default)]
    kind: String,
    #[serde(default)]
    icon: String,
    #[serde(default)]
    initial: String,
}

pub async fn create_account(
    session: Session,
    auth: AuthSession,
    State(state): State<AppState>,
    Form(f): Form<NewAccount>,
) -> Result<Redirect, AppError> {
    let user = auth.user.ok_or(AppError::Forbidden)?;
    let pool = &state.pool;
    let project = resolve_project(&session, pool, user.id).await?;
    require_member(pool, project.id, user.id, "editor").await?;
    if f.csrf != csrf_token(&session).await {
        return Ok(Redirect::to("/accounts?err=csrf"));
    }
    let name = f.name.trim();
    if name.is_empty() {
        return Ok(Redirect::to("/accounts"));
    }
    let kind = match f.kind.as_str() {
        "card" | "bank" | "savings" | "cash" => f.kind.as_str(),
        _ => "cash",
    };
    let icon = if f.icon.trim().is_empty() {
        "👛"
    } else {
        f.icon.trim()
    };
    db::create_account(pool, project.id, name, kind, icon, parse_amount(&f.initial)).await?;
    Ok(Redirect::to("/accounts"))
}

#[derive(Deserialize)]
pub struct DelForm {
    #[serde(default)]
    csrf: String,
}

pub async fn delete_account(
    session: Session,
    auth: AuthSession,
    State(state): State<AppState>,
    Path(id): Path<uuid::Uuid>,
    Form(f): Form<DelForm>,
) -> Result<Redirect, AppError> {
    let user = auth.user.ok_or(AppError::Forbidden)?;
    let pool = &state.pool;
    let project = resolve_project(&session, pool, user.id).await?;
    require_member(pool, project.id, user.id, "editor").await?;
    if f.csrf != csrf_token(&session).await {
        return Ok(Redirect::to("/accounts?err=csrf"));
    }
    let ok = db::delete_account(pool, project.id, id).await?;
    Ok(Redirect::to(if ok {
        "/accounts"
    } else {
        "/accounts?err=uso"
    }))
}

// ---- Categories ----

pub async fn categories(
    session: Session,
    auth: AuthSession,
    State(state): State<AppState>,
    Query(q): Query<ErrQuery>,
) -> Result<Markup, AppError> {
    let user = auth.user.ok_or(AppError::Forbidden)?;
    let pool = &state.pool;
    let project = resolve_project(&session, pool, user.id).await?;
    let categories = db::categories(pool, project.id).await?;
    let members = db::members(pool, project.id).await?;
    let projects = db::projects_all(pool, user.id).await?;
    let csrf = csrf_token(&session).await;
    let editable = can_edit(pool, project.id, user.id).await;

    let content = pages::manage::categories_page(&csrf, &categories, editable, err_message(&q.err));
    Ok(base(
        "Categorías",
        Shell {
            project: &project,
            members: &members,
            projects: &projects,
            user_name: &user.name,
            active: "categories",
        },
        content,
    ))
}

#[derive(Deserialize)]
pub struct NewCategory {
    #[serde(default)]
    csrf: String,
    #[serde(default)]
    name: String,
    #[serde(default)]
    kind: String,
    #[serde(default)]
    icon: String,
    #[serde(default)]
    color: String,
}

pub async fn create_category(
    session: Session,
    auth: AuthSession,
    State(state): State<AppState>,
    Form(f): Form<NewCategory>,
) -> Result<Redirect, AppError> {
    let user = auth.user.ok_or(AppError::Forbidden)?;
    let pool = &state.pool;
    let project = resolve_project(&session, pool, user.id).await?;
    require_member(pool, project.id, user.id, "editor").await?;
    if f.csrf != csrf_token(&session).await {
        return Ok(Redirect::to("/categories?err=csrf"));
    }
    let name = f.name.trim();
    if name.is_empty() {
        return Ok(Redirect::to("/categories"));
    }
    let kind = if f.kind == "income" {
        "income"
    } else {
        "expense"
    };
    let icon = if f.icon.trim().is_empty() {
        "🏷"
    } else {
        f.icon.trim()
    };
    let color = if f.color.trim().is_empty() {
        "var(--c-blue)"
    } else {
        f.color.trim()
    };
    db::create_category(pool, project.id, name, icon, color, kind).await?;
    Ok(Redirect::to("/categories"))
}

pub async fn delete_category(
    session: Session,
    auth: AuthSession,
    State(state): State<AppState>,
    Path(key): Path<String>,
    Form(f): Form<DelForm>,
) -> Result<Redirect, AppError> {
    let user = auth.user.ok_or(AppError::Forbidden)?;
    let pool = &state.pool;
    let project = resolve_project(&session, pool, user.id).await?;
    require_member(pool, project.id, user.id, "editor").await?;
    if f.csrf != csrf_token(&session).await {
        return Ok(Redirect::to("/categories?err=csrf"));
    }
    let ok = db::delete_category(pool, project.id, &key).await?;
    Ok(Redirect::to(if ok {
        "/categories"
    } else {
        "/categories?err=uso"
    }))
}

// ---- Budgets ----

#[derive(Deserialize)]
pub struct NewBudget {
    #[serde(default)]
    csrf: String,
    #[serde(default)]
    cat: String,
    #[serde(default)]
    amount: String,
    #[serde(default)]
    period: String,
}

pub async fn create_budget(
    session: Session,
    auth: AuthSession,
    State(state): State<AppState>,
    Form(f): Form<NewBudget>,
) -> Result<Redirect, AppError> {
    let user = auth.user.ok_or(AppError::Forbidden)?;
    let pool = &state.pool;
    let project = resolve_project(&session, pool, user.id).await?;
    require_member(pool, project.id, user.id, "editor").await?;
    if f.csrf != csrf_token(&session).await {
        return Ok(Redirect::to("/budgets?err=csrf"));
    }
    let cat = f.cat.trim();
    let amount = parse_amount(&f.amount);
    if cat.is_empty() || amount.is_zero() {
        return Ok(Redirect::to("/budgets"));
    }
    let period = match f.period.as_str() {
        "weekly" | "yearly" | "monthly" => f.period.as_str(),
        _ => "monthly",
    };
    db::upsert_budget(pool, project.id, cat, amount, period).await?;
    Ok(Redirect::to("/budgets"))
}

pub async fn delete_budget(
    session: Session,
    auth: AuthSession,
    State(state): State<AppState>,
    Path(cat): Path<String>,
    Form(f): Form<DelForm>,
) -> Result<Redirect, AppError> {
    let user = auth.user.ok_or(AppError::Forbidden)?;
    let pool = &state.pool;
    let project = resolve_project(&session, pool, user.id).await?;
    require_member(pool, project.id, user.id, "editor").await?;
    if f.csrf != csrf_token(&session).await {
        return Ok(Redirect::to("/budgets?err=csrf"));
    }
    db::delete_budget(pool, project.id, &cat).await?;
    Ok(Redirect::to("/budgets"))
}
