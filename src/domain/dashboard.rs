//! Curated dashboard aggregates.
//!
//! These mirror the presentation series the prototype hardcodes in `data.js`
//! (`trend`, `byCat`, and the monthly income scalar). They represent "junio"
//! reporting rollups that do not derive from the 12 sample transactions, so
//! for now they live here as typed constants. A later phase replaces them with
//! real aggregate queries over `transactions`.

/// Monthly income for June (prototype `Dashboard` scalar `ingresos`).
pub const INGRESOS: i64 = 4_650_000;

/// End-of-month projection shown in the overspend alert.
pub const OCIO_PROJECTION: i64 = 268_000;

pub struct TrendPoint {
    pub m: &'static str,
    pub gasto: i64,
    pub ingreso: i64,
}

/// Income vs expense over the last 6 months (values in thousands), for the bar chart.
pub fn trend() -> Vec<TrendPoint> {
    vec![
        TrendPoint {
            m: "Ene",
            gasto: 3120,
            ingreso: 4200,
        },
        TrendPoint {
            m: "Feb",
            gasto: 3680,
            ingreso: 4200,
        },
        TrendPoint {
            m: "Mar",
            gasto: 2940,
            ingreso: 4500,
        },
        TrendPoint {
            m: "Abr",
            gasto: 3520,
            ingreso: 4200,
        },
        TrendPoint {
            m: "May",
            gasto: 4010,
            ingreso: 4650,
        },
        TrendPoint {
            m: "Jun",
            gasto: 2640,
            ingreso: 4200,
        },
    ]
}

/// Spend by category this month (category key, amount), for the donut + totals.
pub fn by_cat() -> Vec<(&'static str, i64)> {
    vec![
        ("hogar", 1_650_000),
        ("mercado", 612_300),
        ("restaurant", 388_000),
        ("servicios", 328_300),
        ("ocio", 224_900),
        ("transporte", 161_200),
        ("salud", 64_200),
    ]
}
