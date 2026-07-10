use std::collections::HashMap;

use axum::extract::{Query, State};
use axum::http::HeaderMap;
use maud::Markup;
use serde::Deserialize;
use tower_sessions::Session;

use crate::access::resolve_project;
use crate::auth::AuthSession;
use crate::db;
use crate::domain::models::Tx;
use crate::error::AppError;
use crate::state::AppState;
use crate::views::layout::{base, Shell};
use crate::views::pages;

#[derive(Deserialize, Default)]
pub struct TxFilters {
    #[serde(default)]
    q: Option<String>,
    #[serde(default)]
    cat: Option<String>,
    #[serde(default)]
    member: Option<String>,
}

pub async fn transactions(
    session: Session,
    auth: AuthSession,
    State(state): State<AppState>,
    Query(f): Query<TxFilters>,
    headers: HeaderMap,
) -> Result<Markup, AppError> {
    let user = auth
        .user
        .ok_or_else(|| anyhow::anyhow!("unauthenticated"))?;
    let pool = &state.pool;
    let project = resolve_project(&session, pool, user.id).await?;
    let members = db::members(pool, project.id).await?;
    let accounts = db::accounts(pool, project.id).await?;
    let categories = db::categories(pool, project.id).await?;
    let all = db::all_transactions(pool, project.id).await?;
    let count = all.len() as i64;

    let q = f.q.unwrap_or_default();
    let cat = f.cat.unwrap_or_default();
    let member = f.member.unwrap_or_default();

    // Filter in Rust (small dataset). cat matches by category name; member by id.
    let cat_name: HashMap<&str, &str> = categories
        .iter()
        .map(|c| (c.key.as_str(), c.name.as_str()))
        .collect();
    let ql = q.to_lowercase();
    let filtered: Vec<Tx> = all
        .into_iter()
        .filter(|t| {
            if !ql.is_empty() && !t.descr.to_lowercase().contains(&ql) {
                return false;
            }
            if !cat.is_empty()
                && cat != "Todas"
                && t.cat
                    .as_deref()
                    .and_then(|k| cat_name.get(k).copied())
                    .unwrap_or("")
                    != cat
            {
                return false;
            }
            if !member.is_empty() && member != "Todos" && t.who.to_string() != member {
                return false;
            }
            true
        })
        .collect();

    // HTMX filter request → return just the table fragment.
    if headers.contains_key("HX-Request") {
        return Ok(pages::transactions::table(
            &categories,
            &accounts,
            &members,
            &filtered,
        ));
    }

    let projects = db::projects_all(pool, user.id).await?;
    let content = pages::transactions::page(
        &project,
        count,
        &categories,
        &accounts,
        &members,
        &filtered,
        &q,
        &cat,
        &member,
    );
    Ok(base(
        "Transacciones",
        Shell {
            project: &project,
            members: &members,
            projects: &projects,
            user_name: &user.name,
            active: "tx",
        },
        content,
    ))
}

pub async fn budgets(
    session: Session,
    auth: AuthSession,
    State(state): State<AppState>,
) -> Result<Markup, AppError> {
    let user = auth
        .user
        .ok_or_else(|| anyhow::anyhow!("unauthenticated"))?;
    let pool = &state.pool;
    let project = resolve_project(&session, pool, user.id).await?;
    let members = db::members(pool, project.id).await?;
    let categories = db::categories(pool, project.id).await?;
    let budgets = db::budgets(pool, project.id).await?;
    let projects = db::projects_all(pool, user.id).await?;
    let csrf = crate::routes::auth::csrf_token(&session).await;
    let editable = matches!(
        db::member_role(pool, project.id, user.id).await?.as_deref(),
        Some("owner") | Some("editor")
    );

    let content = pages::budgets::render(&csrf, &categories, &budgets, editable);
    Ok(base(
        "Presupuestos",
        Shell {
            project: &project,
            members: &members,
            projects: &projects,
            user_name: &user.name,
            active: "budgets",
        },
        content,
    ))
}

pub async fn investments(
    session: Session,
    auth: AuthSession,
    State(state): State<AppState>,
) -> Result<Markup, AppError> {
    let user = auth
        .user
        .ok_or_else(|| anyhow::anyhow!("unauthenticated"))?;
    let pool = &state.pool;
    let project = resolve_project(&session, pool, user.id).await?;
    let members = db::members(pool, project.id).await?;
    let inv = db::investments(pool, project.id).await?;
    let projects = db::projects_all(pool, user.id).await?;

    let content = pages::investments::render(&inv);
    Ok(base(
        "Inversiones",
        Shell {
            project: &project,
            members: &members,
            projects: &projects,
            user_name: &user.name,
            active: "investments",
        },
        content,
    ))
}

pub async fn projects(
    session: Session,
    auth: AuthSession,
    State(state): State<AppState>,
) -> Result<Markup, AppError> {
    let user = auth
        .user
        .ok_or_else(|| anyhow::anyhow!("unauthenticated"))?;
    let pool = &state.pool;
    let project = resolve_project(&session, pool, user.id).await?;
    let members = db::members(pool, project.id).await?;

    let all = db::projects_all(pool, user.id).await?;
    let mut members_by_project: HashMap<uuid::Uuid, Vec<crate::domain::models::Member>> =
        HashMap::new();
    for p in &all {
        members_by_project.insert(p.id, db::members(pool, p.id).await?);
    }
    let people = db::all_people(pool).await?;

    // Convert each project to the base currency before aggregating (FX).
    let rates = db::fx_rates(pool).await.unwrap_or_default();
    let totals = crate::domain::fx::aggregate(&all, &rates);
    let content = pages::projects::render(
        &all,
        &members_by_project,
        people.len(),
        project.id,
        totals,
        crate::domain::fx::BASE_CURRENCY,
    );
    Ok(base(
        "Proyectos",
        Shell {
            project: &project,
            members: &members,
            projects: &all,
            user_name: &user.name,
            active: "projects",
        },
        content,
    ))
}
