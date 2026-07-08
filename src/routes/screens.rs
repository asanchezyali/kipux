use std::collections::HashMap;

use axum::extract::State;
use maud::Markup;

use crate::auth::AuthSession;
use crate::db;
use crate::error::AppError;
use crate::state::AppState;
use crate::views::layout::{base, Shell};
use crate::views::pages;

pub async fn transactions(
    auth: AuthSession,
    State(state): State<AppState>,
) -> Result<Markup, AppError> {
    let user = auth
        .user
        .ok_or_else(|| anyhow::anyhow!("unauthenticated"))?;
    let pool = &state.pool;
    let project = db::default_project(pool, user.id).await?;
    let members = db::members(pool, project.id).await?;
    let accounts = db::accounts(pool, project.id).await?;
    let categories = db::categories(pool, project.id).await?;
    let txs = db::all_transactions(pool, project.id).await?;
    let projects = db::projects_all(pool, user.id).await?;

    let content = pages::transactions::render(&project, &categories, &accounts, &members, &txs);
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

pub async fn budgets(auth: AuthSession, State(state): State<AppState>) -> Result<Markup, AppError> {
    let user = auth
        .user
        .ok_or_else(|| anyhow::anyhow!("unauthenticated"))?;
    let pool = &state.pool;
    let project = db::default_project(pool, user.id).await?;
    let members = db::members(pool, project.id).await?;
    let categories = db::categories(pool, project.id).await?;
    let budgets = db::budgets(pool, project.id).await?;
    let projects = db::projects_all(pool, user.id).await?;

    let content = pages::budgets::render(&categories, &budgets);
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
    auth: AuthSession,
    State(state): State<AppState>,
) -> Result<Markup, AppError> {
    let user = auth
        .user
        .ok_or_else(|| anyhow::anyhow!("unauthenticated"))?;
    let pool = &state.pool;
    let project = db::default_project(pool, user.id).await?;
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
    auth: AuthSession,
    State(state): State<AppState>,
) -> Result<Markup, AppError> {
    let user = auth
        .user
        .ok_or_else(|| anyhow::anyhow!("unauthenticated"))?;
    let pool = &state.pool;
    let project = db::default_project(pool, user.id).await?;
    let members = db::members(pool, project.id).await?;

    let all = db::projects_all(pool, user.id).await?;
    let mut members_by_project: HashMap<uuid::Uuid, Vec<crate::domain::models::Member>> =
        HashMap::new();
    for p in &all {
        members_by_project.insert(p.id, db::members(pool, p.id).await?);
    }
    let people = db::all_people(pool).await?;

    let content = pages::projects::render(&all, &members_by_project, people.len(), project.id);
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
