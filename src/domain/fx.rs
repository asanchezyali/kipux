//! Multi-currency conversion. The app's base currency is COP (money is
//! formatted es-CO throughout); `fx_rates` holds COP-per-unit rates so the
//! global Projects view can aggregate projects that use different currencies.

use std::collections::HashMap;

use rust_decimal::Decimal;

use crate::domain::models::ProjectCard;

/// The base currency all cross-project aggregates are expressed in.
pub const BASE_CURRENCY: &str = "COP";

/// Convert `amount` (in `currency`) to the base currency using the rate table
/// (COP per 1 unit). An unknown currency is treated as already-base (rate 1),
/// so a missing rate never silently zeroes a balance.
pub fn to_base(amount: Decimal, currency: &str, rates: &HashMap<String, Decimal>) -> Decimal {
    let rate = rates.get(currency).copied().unwrap_or(Decimal::ONE);
    amount * rate
}

/// Aggregate `(net, spent, budget)` across projects, each converted to base.
pub fn aggregate(
    projects: &[ProjectCard],
    rates: &HashMap<String, Decimal>,
) -> (Decimal, Decimal, Decimal) {
    projects.iter().fold(
        (Decimal::ZERO, Decimal::ZERO, Decimal::ZERO),
        |(net, spent, budget), p| {
            (
                net + to_base(p.balance, &p.currency, rates),
                spent + to_base(p.spent, &p.currency, rates),
                budget + to_base(p.budget, &p.currency, rates),
            )
        },
    )
}
