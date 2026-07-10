use axum::extract::State;
use maud::Markup;
use tower_sessions::Session;

use crate::access::resolve_project;
use crate::auth::AuthSession;
use crate::db;
use crate::error::AppError;
use crate::state::AppState;
use crate::views::layout::{base, Shell};
use crate::views::pages;

pub async fn index(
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
    let accounts = db::accounts(pool, project.id).await?;
    let categories = db::categories(pool, project.id).await?;
    let txs = db::recent_transactions(pool, project.id, 6).await?;
    let budgets = db::budgets(pool, project.id).await?;
    let projects = db::projects_all(pool, user.id).await?;

    // Real chart/KPI aggregates.
    let by_cat = db::expense_by_category(pool, project.id).await?;
    let (ingresos, gastos) = db::income_expense_totals(pool, project.id).await?;
    let trend: Vec<crate::domain::dashboard::TrendPoint> = db::monthly_trend(pool, project.id)
        .await?
        .into_iter()
        .map(
            |(mon, income, expense)| crate::domain::dashboard::TrendPoint {
                m: crate::domain::dashboard::month_abbr(mon).to_string(),
                gasto: expense.round().to_string().parse().unwrap_or(0),
                ingreso: income.round().to_string().parse().unwrap_or(0),
            },
        )
        .collect();

    let content = pages::dashboard::render(
        &user.name,
        &project,
        &categories,
        &accounts,
        &budgets,
        &txs,
        &by_cat,
        &trend,
        ingresos,
        gastos,
    );
    Ok(base(
        "Dashboard",
        Shell {
            project: &project,
            members: &members,
            projects: &projects,
            user_name: &user.name,
            active: "dash",
        },
        content,
    ))
}
