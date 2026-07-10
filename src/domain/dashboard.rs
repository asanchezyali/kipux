//! Dashboard chart types.

pub struct TrendPoint {
    pub m: String,
    pub gasto: i64,
    pub ingreso: i64,
}

/// Spanish 3-letter month abbreviation for a 1-based month number.
pub fn month_abbr(m: i32) -> &'static str {
    const NAMES: [&str; 12] = [
        "Ene", "Feb", "Mar", "Abr", "May", "Jun", "Jul", "Ago", "Sep", "Oct", "Nov", "Dic",
    ];
    NAMES[(m - 1).rem_euclid(12) as usize]
}
