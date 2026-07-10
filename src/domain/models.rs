use rust_decimal::Decimal;
use sqlx::FromRow;
use uuid::Uuid;

#[derive(FromRow, Clone, Debug)]
pub struct Project {
    pub id: Uuid,
    pub name: String,
    pub icon: String,
    pub color: String,
    pub currency: String,
    pub balance: Decimal,
}

#[derive(FromRow, Clone, Debug)]
pub struct Member {
    pub id: Uuid,
    pub name: String,
    pub initials: String,
    pub color: String,
    pub role: String,
}

#[derive(FromRow, Clone, Debug)]
pub struct Account {
    pub id: Uuid,
    pub name: String,
    pub kind: String,
    pub icon: String,
    pub balance: Decimal,
}

#[derive(FromRow, Clone, Debug)]
pub struct Category {
    pub key: String,
    pub name: String,
    pub icon: String,
    pub color: String,
    pub kind: String,
}

#[derive(FromRow, Clone, Debug)]
pub struct Tx {
    pub id: Uuid,
    /// None for transfers (no category).
    pub cat: Option<String>,
    pub descr: String,
    pub account_id: Uuid,
    pub who: Uuid,
    pub amount: Decimal,
    pub occurred_label: String,
    pub flag: Option<String>,
    pub kind: String,
}

#[derive(FromRow, Clone, Debug)]
pub struct Budget {
    pub cat: String,
    pub budget: Decimal,
    pub spent: Decimal,
}

/// Project summary row for the global Projects screen.
#[derive(FromRow, Clone, Debug)]
pub struct ProjectCard {
    pub id: Uuid,
    pub name: String,
    pub icon: String,
    pub color: String,
    pub currency: String,
    pub balance: Decimal,
    pub spent: Decimal,
    pub budget: Decimal,
    pub role: String,
    pub delta: String,
    pub delta_good: bool,
    /// JSON array of numbers, e.g. "[12,12.4,13]".
    pub spark: String,
}

#[derive(FromRow, Clone, Debug)]
pub struct Receipt {
    pub id: Uuid,
    pub merchant: Option<String>,
    pub occurred_label: Option<String>,
    pub currency: Option<String>,
    pub total: Decimal,
    pub status: String,
}

#[derive(FromRow, Clone, Debug)]
pub struct ReceiptItem {
    pub id: Uuid,
    pub description: String,
    pub qty: Decimal,
    pub amount: Decimal,
}

#[derive(FromRow, Clone, Debug)]
pub struct Investment {
    pub id: Uuid,
    pub name: String,
    pub asset_type: String,
    pub icon: String,
    pub platform: String,
    pub basis: Decimal,
    pub value: Decimal,
    pub src: String,
    pub flows: i32,
}
