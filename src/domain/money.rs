use rust_decimal::Decimal;

/// Group an integer's digits with "." thousands separators (es-CO style).
fn group_thousands(digits: &str) -> String {
    let len = digits.len();
    let mut out = String::with_capacity(len + len / 3);
    for (i, ch) in digits.chars().enumerate() {
        if i > 0 && (len - i).is_multiple_of(3) {
            out.push('.');
        }
        out.push(ch);
    }
    out
}

/// `$3.428.900` — es-CO grouping, no decimals. Negative → `-$184.300`.
/// Mirrors the prototype's `DATA.fmt`.
pub fn fmt(n: Decimal) -> String {
    let neg = n.is_sign_negative() && !n.is_zero();
    let abs = n.abs().trunc();
    let grouped = group_thousands(&abs.to_string());
    if neg {
        format!("-${grouped}")
    } else {
        format!("${grouped}")
    }
}

/// `$14,8M` — millions with 1 decimal, comma decimal separator.
/// Negative → `-$5,2M` (sign before `$`, like `fmt`). Mirrors `DATA.fmtK`.
pub fn fmt_k(n: Decimal) -> String {
    let neg = n.is_sign_negative() && !n.is_zero();
    let millions = (n.abs() / Decimal::from(1_000_000)).round_dp(1);
    let s = millions.normalize().to_string().replace('.', ",");
    if neg {
        format!("-${s}M")
    } else {
        format!("${s}M")
    }
}
