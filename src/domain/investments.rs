//! Curated investment reporting series (prototype `data.js::invSeries`).
//! Contributions vs market value over the last 7 months, in millions.

pub struct InvPoint {
    pub m: &'static str,
    pub aportes: f64,
    pub valor: f64,
}

pub fn inv_series() -> Vec<InvPoint> {
    vec![
        InvPoint {
            m: "Dic",
            aportes: 14.0,
            valor: 14.0,
        },
        InvPoint {
            m: "Ene",
            aportes: 16.5,
            valor: 16.9,
        },
        InvPoint {
            m: "Feb",
            aportes: 18.5,
            valor: 19.4,
        },
        InvPoint {
            m: "Mar",
            aportes: 20.0,
            valor: 21.2,
        },
        InvPoint {
            m: "Abr",
            aportes: 22.5,
            valor: 24.1,
        },
        InvPoint {
            m: "May",
            aportes: 22.5,
            valor: 25.6,
        },
        InvPoint {
            m: "Jun",
            aportes: 22.5,
            valor: 26.2,
        },
    ]
}

/// Human label per asset type (prototype `ASSET_LABEL`).
pub fn asset_label(kind: &str) -> &'static str {
    match kind {
        "stock" => "Acciones",
        "crypto" => "Cripto",
        "fixed" => "Renta fija",
        "biz" => "Negocio",
        _ => "Otro",
    }
}

/// Accent color per asset type (prototype `ASSET_COLOR`).
pub fn asset_color(kind: &str) -> &'static str {
    match kind {
        "stock" => "var(--c-blue)",
        "crypto" => "var(--c-amber)",
        "fixed" => "var(--c-teal)",
        "biz" => "var(--c-violet)",
        _ => "var(--tx-2)",
    }
}
