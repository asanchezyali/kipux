use axum::body::Body;
use axum::extract::State;
use axum::http::HeaderValue;
use axum::response::{IntoResponse, Redirect, Response};
use axum::Form;
use rust_decimal::Decimal;
use serde::Deserialize;
use tower_sessions::Session;

use crate::auth::AuthSession;
use crate::db;
use crate::domain::models::{Account, Category, Project};
use crate::domain::money::fmt;
use crate::routes::auth::csrf_token;
use crate::sse::{self, Event};
use crate::state::AppState;
use crate::views::{components, modals, pages};

fn pct_of(spent: Decimal, budget: Decimal) -> i64 {
    if budget.is_zero() {
        return 0;
    }
    (spent / budget * Decimal::from(100))
        .round()
        .to_string()
        .parse()
        .unwrap_or(0)
}

/// After a successful create, broadcast the new row (and an overspend toast).
async fn emit_after_create(
    state: &AppState,
    project: &Project,
    categories: &[Category],
    accounts: &[Account],
) {
    let pool = &state.pool;
    let members = db::members(pool, project.id).await.unwrap_or_default();
    let Ok(Some(t)) = db::latest_transaction(pool, project.id).await else {
        return;
    };

    let row = pages::transactions::row_from(&t, categories, accounts, &members).into_string();
    sse::publish(
        &state.events,
        Event {
            project_id: project.id,
            name: "tx-added",
            data: row,
        },
    );

    // Overspend alert when the affected category's budget is now over.
    if t.kind == "expense" {
        if let Some(cat_key) = t.cat.as_deref() {
            let budgets = db::budgets(pool, project.id).await.unwrap_or_default();
            if let Some(b) = budgets.iter().find(|b| b.cat == cat_key) {
                let pct = pct_of(b.spent, b.budget);
                if pct > 100 {
                    let name = categories
                        .iter()
                        .find(|c| c.key == cat_key)
                        .map(|c| c.name.as_str())
                        .unwrap_or(cat_key);
                    let msg = format!(
                        "{name} superó el presupuesto: {pct}% ({} de {}).",
                        fmt(b.spent),
                        fmt(b.budget)
                    );
                    sse::publish(
                        &state.events,
                        Event {
                            project_id: project.id,
                            name: "budget-alert",
                            data: components::toast(&msg).into_string(),
                        },
                    );
                }
            }
        }
    }
}

#[derive(Deserialize)]
pub struct CreateTx {
    #[serde(default)]
    csrf: String,
    #[serde(default)]
    cat: String,
    #[serde(default)]
    amount: String,
    #[serde(default)]
    concept: String,
    #[serde(default)]
    account_id: String,
    #[serde(default)]
    from_account_id: String,
    #[serde(default)]
    to_account_id: String,
    #[serde(default)]
    kind: String,
}

/// Parse a COP amount string ("184.300", "$1.650.000") into an integer Decimal.
fn parse_amount(s: &str) -> Option<Decimal> {
    let digits: String = s.chars().filter(|c| c.is_ascii_digit()).collect();
    if digits.is_empty() {
        return None;
    }
    digits.parse::<i64>().ok().map(Decimal::from)
}

fn hx_redirect(to: &'static str) -> Response {
    let mut r = Response::new(Body::empty());
    r.headers_mut()
        .insert("hx-redirect", HeaderValue::from_static(to));
    r
}

pub async fn create(
    session: Session,
    auth: AuthSession,
    State(state): State<AppState>,
    Form(f): Form<CreateTx>,
) -> Response {
    let Some(user) = auth.user else {
        return Redirect::to("/login").into_response();
    };
    let pool = &state.pool;
    let project = match crate::access::resolve_project(&session, pool, user.id).await {
        Ok(p) => p,
        Err(_) => return hx_redirect("/"),
    };
    let categories = db::categories(pool, project.id).await.unwrap_or_default();
    let accounts = db::accounts(pool, project.id).await.unwrap_or_default();
    let token = csrf_token(&session).await;

    let render_err =
        |msg: &str| modals::quick_add(&token, Some(msg), &categories, &accounts).into_response();

    if f.csrf != token {
        return render_err("Tu sesión expiró, intenta de nuevo.");
    }
    let Some(amount) = parse_amount(&f.amount) else {
        return render_err("Ingresa un monto válido.");
    };
    if amount.is_zero() {
        return render_err("El monto no puede ser cero.");
    }

    let kind = f.kind.trim();

    // Transfer: move money between two of the project's accounts (not an expense).
    if kind == "transfer" {
        let (Ok(from), Ok(to)) = (
            uuid::Uuid::parse_str(f.from_account_id.trim()),
            uuid::Uuid::parse_str(f.to_account_id.trim()),
        ) else {
            return render_err("Selecciona las cuentas de origen y destino.");
        };
        let descr = match f.concept.trim() {
            "" => "Transferencia".to_string(),
            d => d.to_string(),
        };
        return match db::create_transfer(pool, project.id, user.id, from, to, amount, &descr).await
        {
            Ok(true) => {
                emit_after_create(&state, &project, &categories, &accounts).await;
                hx_redirect("/transactions")
            }
            Ok(false) => render_err("Elige dos cuentas distintas del mismo proyecto."),
            Err(_) => render_err("No se pudo registrar la transferencia."),
        };
    }

    let Ok(account_id) = uuid::Uuid::parse_str(f.account_id.trim()) else {
        return render_err("Selecciona una cuenta.");
    };
    let income = kind == "income";
    let descr = match f.concept.trim() {
        "" if income => "Ingreso".to_string(),
        "" => "Transacción".to_string(),
        d => d.to_string(),
    };
    // Income → positive amount + income category; expense → negative + picked category.
    let (signed, cat, tx_kind) = if income {
        (amount, "ingreso".to_string(), "income")
    } else {
        // Use the picked category only if it's a real expense category; otherwise
        // fall back to the first expense category (never an income key → the
        // transaction would be mislabeled — nor an empty key → FK violation).
        let provided = f.cat.trim();
        let is_expense = |k: &str| categories.iter().any(|c| c.key == k && c.kind == "expense");
        let cat = if !provided.is_empty() && is_expense(provided) {
            provided.to_string()
        } else if let Some(c) = categories.iter().find(|c| c.kind == "expense") {
            c.key.clone()
        } else {
            return render_err("El proyecto no tiene categorías de gasto.");
        };
        (-amount, cat, "expense")
    };

    match db::create_transaction(
        pool, project.id, user.id, &cat, &descr, account_id, signed, tx_kind, None,
    )
    .await
    {
        Ok(true) => {
            emit_after_create(&state, &project, &categories, &accounts).await;
            hx_redirect("/transactions")
        }
        Ok(false) => render_err("La cuenta no pertenece al proyecto."),
        Err(_) => render_err("No se pudo guardar la transacción."),
    }
}
