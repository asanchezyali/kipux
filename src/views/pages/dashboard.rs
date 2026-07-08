//! Dashboard screen, ported 1:1 from the prototype's `screens-desktop.jsx::Dashboard`.

use std::collections::HashMap;

use maud::{html, Markup};
use rust_decimal::Decimal;
use uuid::Uuid;

use crate::domain::dashboard::{self, INGRESOS, OCIO_PROJECTION};
use crate::domain::models::{Account, Budget, Category, Project, Tx};
use crate::domain::money::{fmt, fmt_k};
use crate::views::components::{bar_chart, donut, kpi, progress, segmented, tx_row, DonutSeg};

pub fn render(
    user_name: &str,
    project: &Project,
    categories: &[Category],
    accounts: &[Account],
    budgets: &[Budget],
    txs: &[Tx],
) -> Markup {
    let first_name = user_name.split_whitespace().next().unwrap_or(user_name);
    let cat_by_key: HashMap<&str, &Category> =
        categories.iter().map(|c| (c.key.as_str(), c)).collect();
    let acc_by_id: HashMap<Uuid, &Account> = accounts.iter().map(|a| (a.id, a)).collect();

    let by_cat = dashboard::by_cat();
    let total_gasto: Decimal = by_cat.iter().map(|(_, v)| Decimal::from(*v)).sum();
    let ingresos = Decimal::from(INGRESOS);
    let ahorro = ingresos - total_gasto;
    let balance = project.balance;

    // Donut: top-6 categories by spend; legend percentages over the full total.
    let donut_segs: Vec<DonutSeg> = by_cat
        .iter()
        .take(6)
        .map(|(k, v)| DonutSeg {
            value: *v as f64,
            color: cat_by_key
                .get(k)
                .map(|c| c.color.clone())
                .unwrap_or_default(),
        })
        .collect();

    html! {
        div class="screen-enter" style="display:flex;flex-direction:column;gap:var(--gap)" {
            // greeting
            div style="display:flex;align-items:center;justify-content:space-between;gap:16px" {
                div {
                    div style="font-size:24px;font-weight:600;letter-spacing:-0.02em" { "Hola, " (first_name) " 👋" }
                    div style="color:var(--tx-2);font-size:13.5px;margin-top:4px" {
                        "Esto pasó en " b style="color:var(--tx-1)" { (project.name) } " durante junio."
                    }
                }
                div style="display:flex;gap:10px" {
                    (segmented(&["Mes", "Trimestre", "Año"], "Mes"))
                    a class="btn btn-white" href="#" { "+ Nuevo" }
                }
            }

            // KPIs
            div style="display:grid;grid-template-columns:repeat(4,1fr);gap:var(--gap)" {
                (kpi("Balance total", &fmt_k(balance), "3,2%", true, &[12.0, 12.4, 13.0, 12.6, 14.0, 14.8], "var(--accent)"))
                (kpi("Ingresos · jun", &fmt(ingresos), "0%", true, &[4.2, 4.2, 4.5, 4.2, 4.65, 4.65], "var(--accent)"))
                (kpi("Gastos · jun", &fmt(total_gasto), "34% vs may", true, &[3.1, 3.6, 2.9, 3.5, 4.0, 2.6], "var(--c-amber)"))
                (kpi("Ahorro neto", &fmt(ahorro), "meta 30%", true, &[1.1, 0.6, 1.5, 0.7, 0.6, 2.0], "var(--c-violet)"))
            }

            // charts row
            div style="display:grid;grid-template-columns:1.6fr 1fr;gap:var(--gap)" {
                div class="card" style="padding:var(--pad-card)" {
                    div style="display:flex;justify-content:space-between;align-items:center;margin-bottom:4px" {
                        div {
                            div class="eyebrow" style="margin-bottom:6px" { "Flujo mensual" }
                            div style="font-size:17px;font-weight:600" { "Ingresos vs gastos" }
                        }
                        div style="display:flex;gap:14px;font-size:12px;color:var(--tx-1)" {
                            span style="display:flex;align-items:center;gap:6px" { span class="dot" style="background:var(--accent)" {} "Ingreso" }
                            span style="display:flex;align-items:center;gap:6px" { span class="dot" style="background:var(--c-amber)" {} "Gasto" }
                        }
                    }
                    (bar_chart(&dashboard::trend(), 196.0))
                }

                div class="card" style="padding:var(--pad-card)" {
                    div class="eyebrow" style="margin-bottom:6px" { "Distribución · jun" }
                    div style="font-size:17px;font-weight:600;margin-bottom:14px" { "Gasto por categoría" }
                    div style="display:flex;gap:18px;align-items:center" {
                        (donut(&donut_segs, 150.0, 20.0, html! {
                            div {
                                div class="num" style="font-size:17px;font-weight:600" { (fmt_k(total_gasto)) }
                                div style="font-size:10px;color:var(--tx-2)" { "total" }
                            }
                        }))
                        div style="display:flex;flex-direction:column;gap:9px;flex:1;min-width:0" {
                            @for (k, v) in by_cat.iter().take(5) {
                                @let c = cat_by_key.get(k);
                                @let pct = (*v as f64 / total_gasto.to_string().parse::<f64>().unwrap_or(1.0) * 100.0).round() as i64;
                                div style="display:flex;align-items:center;gap:8px;font-size:12px" {
                                    span class="dot" style=(format!("background:{}", c.map(|c| c.color.as_str()).unwrap_or(""))) {}
                                    span style="color:var(--tx-1);flex:1;white-space:nowrap;overflow:hidden;text-overflow:ellipsis" { (c.map(|c| c.name.as_str()).unwrap_or(k)) }
                                    span class="num" style="color:var(--tx-2);font-size:11.5px" { (pct) "%" }
                                }
                            }
                        }
                    }
                }
            }

            // alert + budgets + recent
            div style="display:grid;grid-template-columns:1fr 1.4fr;gap:var(--gap)" {
                // left column
                div style="display:flex;flex-direction:column;gap:var(--gap)" {
                    div class="card" style="padding:var(--pad-card);border-color:color-mix(in oklab, var(--neg) 32%, var(--line))" {
                        div style="display:flex;gap:12px;align-items:flex-start" {
                            div style="font-size:20px" { "⚠️" }
                            div {
                                div style="font-weight:600;font-size:14px" { "Ocio superó el presupuesto" }
                                div style="color:var(--tx-1);font-size:12.5px;margin-top:4px;line-height:1.5" {
                                    "Vas " b class="num neg" { "112%" } " ($224.900 de $200.000). A este ritmo cerrarás junio en " b class="num" { (fmt(Decimal::from(OCIO_PROJECTION))) } "."
                                }
                                a class="btn btn-ghost" href="#" style="margin-top:12px;font-size:12px;padding:7px 12px;display:inline-flex" { "Ver presupuestos →" }
                            }
                        }
                    }
                    div class="card" style="padding:var(--pad-card)" {
                        div class="eyebrow" style="margin-bottom:14px" { "Presupuestos · top" }
                        div style="display:flex;flex-direction:column;gap:14px" {
                            @for b in budgets.iter().take(4) {
                                @let c = cat_by_key.get(b.cat.as_str());
                                @let pct = (b.spent / b.budget * Decimal::from(100)).round().to_string().parse::<i64>().unwrap_or(0);
                                @let pct_col = if pct > 100 { "var(--neg)" } else { "var(--tx-2)" };
                                div {
                                    div style="display:flex;justify-content:space-between;font-size:12.5px;margin-bottom:6px" {
                                        span style="display:flex;gap:7px;align-items:center" { (c.map(|c| c.icon.as_str()).unwrap_or("")) " " (c.map(|c| c.name.as_str()).unwrap_or(&b.cat)) }
                                        span class="num" style=(format!("color:{pct_col}")) { (pct) "%" }
                                    }
                                    (progress(pct as f64, c.map(|c| c.color.as_str()).unwrap_or("var(--accent)"), 7.0))
                                }
                            }
                        }
                    }
                }

                // right: recent tx
                div class="card" style="padding:var(--pad-card)" {
                    div style="display:flex;justify-content:space-between;align-items:center;margin-bottom:14px" {
                        div class="eyebrow" { "Movimientos recientes" }
                        a href="#" style="color:var(--tx-1);font-size:12px;font-weight:600" { "Ver todos →" }
                    }
                    div style="display:flex;flex-direction:column" {
                        @for (i, t) in txs.iter().enumerate() {
                            @if let Some(c) = cat_by_key.get(t.cat.as_str()) {
                                @if let Some(a) = acc_by_id.get(&t.account_id) {
                                    (tx_row(t, c, a, true, i == txs.len() - 1))
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}
