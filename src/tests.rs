//! Integration tests (`#[sqlx::test]` gives each test a clean, migrated DB).
//! Run with: `DATABASE_URL=postgres://kipux:kipux@localhost:5432/kipux cargo test`.

use axum_login::AuthnBackend;
use rust_decimal::Decimal;
use sqlx::PgPool;
use uuid::Uuid;

use crate::auth::{create_user, Backend, Credentials};
use crate::error::AppError;
use crate::{access, db};

async fn user_id(pool: &PgPool, email: &str) -> Uuid {
    sqlx::query_scalar("SELECT id FROM users WHERE email = $1")
        .bind(email)
        .fetch_one(pool)
        .await
        .unwrap()
}

async fn project_balance(pool: &PgPool, pid: Uuid) -> Decimal {
    sqlx::query_scalar("SELECT balance FROM projects WHERE id = $1")
        .bind(pid)
        .fetch_one(pool)
        .await
        .unwrap()
}

fn creds(email: &str, password: &str) -> Credentials {
    Credentials {
        email: email.into(),
        password: password.into(),
        next: None,
        csrf: String::new(),
    }
}

#[sqlx::test]
async fn login_verifies_password(pool: PgPool) {
    assert!(create_user(&pool, "Test", "t@x.com", "secret123")
        .await
        .unwrap());
    let backend = Backend::new(pool.clone());

    assert!(backend
        .authenticate(creds("t@x.com", "secret123"))
        .await
        .unwrap()
        .is_some());
    assert!(backend
        .authenticate(creds("t@x.com", "wrong"))
        .await
        .unwrap()
        .is_none());
    assert!(backend
        .authenticate(creds("nobody@x.com", "secret123"))
        .await
        .unwrap()
        .is_none());
}

#[sqlx::test]
async fn duplicate_email_is_rejected(pool: PgPool) {
    assert!(create_user(&pool, "A", "dup@x.com", "pw123456")
        .await
        .unwrap());
    assert!(!create_user(&pool, "B", "dup@x.com", "pw123456")
        .await
        .unwrap());
}

#[sqlx::test]
async fn non_member_gets_forbidden(pool: PgPool) {
    create_user(&pool, "A", "a@x.com", "pw123456")
        .await
        .unwrap();
    create_user(&pool, "B", "b@x.com", "pw123456")
        .await
        .unwrap();
    let a = user_id(&pool, "a@x.com").await;
    let b = user_id(&pool, "b@x.com").await;

    let pid = db::create_project(&pool, a, "Solo", "🏠", "var(--c-blue)", "COP")
        .await
        .unwrap();

    assert!(access::require_member(&pool, pid, a, "owner").await.is_ok());
    assert!(matches!(
        access::require_member(&pool, pid, b, "viewer").await,
        Err(AppError::Forbidden)
    ));
}

#[sqlx::test]
async fn create_project_seeds_defaults(pool: PgPool) {
    create_user(&pool, "A", "a@x.com", "pw123456")
        .await
        .unwrap();
    let a = user_id(&pool, "a@x.com").await;
    let pid = db::create_project(&pool, a, "P", "🏠", "var(--c-blue)", "COP")
        .await
        .unwrap();

    assert_eq!(db::categories(&pool, pid).await.unwrap().len(), 8);
    assert_eq!(db::accounts(&pool, pid).await.unwrap().len(), 1);
    assert_eq!(
        access::require_member(&pool, pid, a, "owner")
            .await
            .unwrap(),
        "owner"
    );
    // The new project appears among the user's projects.
    let projs = db::projects_all(&pool, a).await.unwrap();
    assert!(projs.iter().any(|p| p.id == pid));
}

#[sqlx::test]
async fn transfer_moves_balance_and_is_not_expense(pool: PgPool) {
    create_user(&pool, "A", "a@x.com", "pw123456")
        .await
        .unwrap();
    let a = user_id(&pool, "a@x.com").await;
    let pid = db::create_project(&pool, a, "P", "🏠", "var(--c-blue)", "COP")
        .await
        .unwrap();
    db::create_account(&pool, pid, "Banco", "bank", "🏦", Decimal::from(1000))
        .await
        .unwrap();

    let accs = db::accounts(&pool, pid).await.unwrap();
    let from = accs.iter().find(|x| x.name == "Efectivo").unwrap().id;
    let to = accs.iter().find(|x| x.name == "Banco").unwrap().id;
    sqlx::query("UPDATE accounts SET balance = 500 WHERE id = $1")
        .bind(from)
        .execute(&pool)
        .await
        .unwrap();

    let proj_before = project_balance(&pool, pid).await;
    assert!(
        db::create_transfer(&pool, pid, a, from, to, Decimal::from(200), "t")
            .await
            .unwrap()
    );

    let accs = db::accounts(&pool, pid).await.unwrap();
    assert_eq!(
        accs.iter().find(|x| x.id == from).unwrap().balance,
        Decimal::from(300)
    );
    assert_eq!(
        accs.iter().find(|x| x.id == to).unwrap().balance,
        Decimal::from(1200)
    );
    // Transfer does not change the project total (not an expense/income).
    assert_eq!(project_balance(&pool, pid).await, proj_before);

    let expenses: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM transactions WHERE project_id = $1 AND kind = 'expense'",
    )
    .bind(pid)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(expenses, 0);
    let transfers: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM transactions WHERE project_id = $1 AND kind = 'transfer'",
    )
    .bind(pid)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(transfers, 1);

    // Same-account transfer is rejected.
    assert!(
        !db::create_transfer(&pool, pid, a, from, from, Decimal::from(10), "t")
            .await
            .unwrap()
    );
}

#[sqlx::test]
async fn transaction_writes_through_to_balances(pool: PgPool) {
    create_user(&pool, "A", "a@x.com", "pw123456")
        .await
        .unwrap();
    let a = user_id(&pool, "a@x.com").await;
    let pid = db::create_project(&pool, a, "P", "🏠", "var(--c-blue)", "COP")
        .await
        .unwrap();
    let acc = db::accounts(&pool, pid).await.unwrap()[0].id;

    let before = project_balance(&pool, pid).await;
    assert!(db::create_transaction(
        &pool,
        pid,
        a,
        "ingreso",
        "Sueldo",
        acc,
        Decimal::from(1000),
        "income",
        None
    )
    .await
    .unwrap());
    assert_eq!(
        project_balance(&pool, pid).await,
        before + Decimal::from(1000)
    );

    // A transaction on an account from another project is rejected.
    let other = db::create_project(&pool, a, "Otro", "🚗", "var(--c-teal)", "COP")
        .await
        .unwrap();
    let other_acc = db::accounts(&pool, other).await.unwrap()[0].id;
    assert!(!db::create_transaction(
        &pool,
        pid,
        a,
        "ingreso",
        "x",
        other_acc,
        Decimal::from(5),
        "income",
        None
    )
    .await
    .unwrap());
}

#[sqlx::test]
async fn invite_accept_grants_role(pool: PgPool) {
    create_user(&pool, "Owner", "o@x.com", "pw123456")
        .await
        .unwrap();
    create_user(&pool, "Guest", "g@x.com", "pw123456")
        .await
        .unwrap();
    let o = user_id(&pool, "o@x.com").await;
    let g = user_id(&pool, "g@x.com").await;
    let pid = db::create_project(&pool, o, "P", "🏠", "var(--c-blue)", "COP")
        .await
        .unwrap();

    db::create_invite(&pool, pid, o, "editor", "tok-123")
        .await
        .unwrap();
    assert_eq!(
        db::accept_invite(&pool, "tok-123", g).await.unwrap(),
        Some(pid)
    );
    assert_eq!(
        access::require_member(&pool, pid, g, "editor")
            .await
            .unwrap(),
        "editor"
    );
    // A used invite cannot be accepted again.
    assert_eq!(db::accept_invite(&pool, "tok-123", g).await.unwrap(), None);
}

// --- Regression tests for the code-review fixes ----------------------------

/// A malicious category name must not break out of the inline <script> that
/// injects category options into the receipt review (stored-XSS regression).
#[test]
fn receipt_review_escapes_category_name() {
    use crate::domain::models::{Account, Category, Receipt, ReceiptItem};
    let cats = vec![Category {
        key: "hack".into(),
        name: "x</script><img src=x onerror=alert(1)>".into(),
        icon: "🧨".into(),
        color: "var(--c-red)".into(),
        kind: "expense".into(),
    }];
    let accounts = vec![Account {
        id: Uuid::new_v4(),
        name: "Efectivo".into(),
        kind: "cash".into(),
        icon: "👛".into(),
        balance: Decimal::ZERO,
    }];
    let receipt = Receipt {
        id: Uuid::new_v4(),
        merchant: Some("Tienda".into()),
        occurred_label: None,
        currency: Some("COP".into()),
        total: Decimal::from(1000),
        status: "parsed".into(),
    };
    let items = vec![ReceiptItem {
        id: Uuid::new_v4(),
        description: "Item".into(),
        qty: Decimal::ONE,
        amount: Decimal::from(1000),
    }];

    let html = crate::views::pages::receipts::review("csrf", &receipt, &items, &cats, &accounts)
        .into_string();

    // No raw closing-tag breakout anywhere (Maud escapes the <option>; the
    // injected JSON escapes '<' to <).
    assert!(
        !html.contains("</script><img"),
        "category name broke out of a tag: {html}"
    );
    assert!(
        html.contains("\\u003c/script"),
        "expected '<' escaped as \\u003c in the injected JSON"
    );
}

/// Confirming a receipt is atomic + idempotent: a second confirm does not
/// create duplicate transactions (partial-failure/retry regression).
#[sqlx::test]
async fn confirm_receipt_is_idempotent(pool: PgPool) {
    use crate::services::claude::{ParsedItem, ParsedReceipt};

    create_user(&pool, "U", "u@x.com", "pw123456")
        .await
        .unwrap();
    let u = user_id(&pool, "u@x.com").await;
    let pid = db::create_project(&pool, u, "P", "🏠", "var(--c-blue)", "COP")
        .await
        .unwrap();
    let acc = db::accounts(&pool, pid).await.unwrap()[0].id;

    let parsed = ParsedReceipt {
        merchant: "Tienda".into(),
        date: String::new(),
        currency: "COP".into(),
        items: vec![
            ParsedItem {
                description: "Leche".into(),
                qty: Decimal::ONE,
                amount: Decimal::from(1000),
            },
            ParsedItem {
                description: "Pan".into(),
                qty: Decimal::ONE,
                amount: Decimal::from(2000),
            },
        ],
        total: Decimal::from(3000),
    };
    let rid = db::create_receipt(&pool, pid, u, "uploads/x.png", &parsed)
        .await
        .unwrap();

    let items = vec![
        (
            "Leche".to_string(),
            "mercado".to_string(),
            Decimal::from(1000),
        ),
        (
            "Pan".to_string(),
            "mercado".to_string(),
            Decimal::from(2000),
        ),
    ];
    let before = project_balance(&pool, pid).await;

    // First confirm creates both.
    match db::confirm_receipt(&pool, pid, rid, u, acc, &items)
        .await
        .unwrap()
    {
        db::ConfirmOutcome::Ok { created, total } => {
            assert_eq!(created, 2);
            assert_eq!(total, Decimal::from(3000));
        }
        _ => panic!("first confirm should succeed"),
    }
    assert_eq!(db::tx_count(&pool, pid).await.unwrap(), 2);
    assert_eq!(
        project_balance(&pool, pid).await,
        before - Decimal::from(3000)
    );

    // Second confirm is a no-op (already confirmed) — no duplicate rows.
    assert!(matches!(
        db::confirm_receipt(&pool, pid, rid, u, acc, &items)
            .await
            .unwrap(),
        db::ConfirmOutcome::AlreadyConfirmed
    ));
    assert_eq!(db::tx_count(&pool, pid).await.unwrap(), 2);
    assert_eq!(
        project_balance(&pool, pid).await,
        before - Decimal::from(3000)
    );
}

/// The global Projects list computes `spent`/`budget` live from transactions
/// and the budgets table (not the stale denormalized project columns).
#[sqlx::test]
async fn projects_all_computes_spent_and_budget_live(pool: PgPool) {
    create_user(&pool, "U", "u2@x.com", "pw123456")
        .await
        .unwrap();
    let u = user_id(&pool, "u2@x.com").await;
    let pid = db::create_project(&pool, u, "Proj", "🏠", "var(--c-blue)", "COP")
        .await
        .unwrap();
    let acc = db::accounts(&pool, pid).await.unwrap()[0].id;

    // An expense of 500 and a budget of 1000 for "mercado".
    db::create_transaction(
        &pool,
        pid,
        u,
        "mercado",
        "Compra",
        acc,
        Decimal::from(-500),
        "expense",
        None,
    )
    .await
    .unwrap();
    db::upsert_budget(&pool, pid, "mercado", Decimal::from(1000), "mensual")
        .await
        .unwrap();

    let card = db::projects_all(&pool, u)
        .await
        .unwrap()
        .into_iter()
        .find(|p| p.id == pid)
        .expect("new project present");
    assert_eq!(card.spent, Decimal::from(500), "spent computed live");
    assert_eq!(card.budget, Decimal::from(1000), "budget summed live");
}
