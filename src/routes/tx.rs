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
use crate::routes::auth::csrf_token;
use crate::state::AppState;
use crate::views::modals;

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
            Ok(true) => hx_redirect("/transactions"),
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
        let cat = match f.cat.trim() {
            "" => categories
                .iter()
                .find(|c| c.key != "ingreso")
                .map(|c| c.key.clone())
                .unwrap_or_default(),
            c => c.to_string(),
        };
        (-amount, cat, "expense")
    };

    match db::create_transaction(
        pool, project.id, user.id, &cat, &descr, account_id, signed, tx_kind,
    )
    .await
    {
        Ok(true) => hx_redirect("/transactions"),
        Ok(false) => render_err("La cuenta no pertenece al proyecto."),
        Err(_) => render_err("No se pudo guardar la transacción."),
    }
}
