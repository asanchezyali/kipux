//! Budgets screen, ported from `screens-desktop.jsx::Budgets`.

use std::collections::HashMap;

use maud::{html, Markup};
use rust_decimal::Decimal;

use crate::domain::models::{Budget, Category};
use crate::domain::money::fmt;
use crate::views::components::{cat_dot, chip_colored, progress, section_head};

// Projection / pacing figures are hardcoded in the prototype.
const PROJECTION: i64 = 4_180_000;
const DAILY_RATE: i64 = 139_400;
const DAYS_LEFT: i64 = 25;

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

pub fn render(categories: &[Category], budgets: &[Budget]) -> Markup {
    let cat_by_key: HashMap<&str, &Category> =
        categories.iter().map(|c| (c.key.as_str(), c)).collect();

    let total_budget: Decimal = budgets.iter().map(|b| b.budget).sum();
    let total_spent: Decimal = budgets.iter().map(|b| b.spent).sum();
    let pct = pct_of(total_spent, total_budget);
    let available = total_budget - total_spent;

    html! {
        div class="screen-enter" {
            (section_head(
                "Junio 2026 · quedan 25 días",
                "Presupuestos",
                html! { a class="btn btn-white" href="#" { "+ Nuevo presupuesto" } },
            ))

            // overview
            div class="card" style="padding:26px var(--pad-card);margin-bottom:var(--gap);display:grid;grid-template-columns:1.2fr 1fr 1fr;gap:28px;align-items:center" {
                div {
                    div class="eyebrow" style="margin-bottom:10px" { "Gastado este mes" }
                    div style="display:flex;align-items:baseline;gap:10px" {
                        span class="num" style="font-size:34px;font-weight:600;letter-spacing:-0.02em" { (fmt(total_spent)) }
                        span class="num" style="color:var(--tx-2);font-size:15px" { "/ " (fmt(total_budget)) }
                    }
                    div style="margin-top:14px;max-width:380px" {
                        (progress(pct as f64, "var(--accent)", 9.0))
                        div style="display:flex;justify-content:space-between;margin-top:8px;font-size:12px;color:var(--tx-2)" {
                            span class="num" { (pct) "% usado" }
                            span class="num" { "Disponible " (fmt(available)) }
                        }
                    }
                }
                div style="border-left:1px solid var(--line);padding-left:28px" {
                    div class="eyebrow" style="margin-bottom:8px" { "Proyección fin de mes" }
                    div class="num" style="font-size:22px;font-weight:600" { (fmt(Decimal::from(PROJECTION))) }
                    div style="font-size:12px;color:var(--pos);margin-top:6px" { "↓ Dentro del presupuesto" }
                }
                div style="border-left:1px solid var(--line);padding-left:28px" {
                    div class="eyebrow" style="margin-bottom:8px" { "Ritmo diario" }
                    div class="num" style="font-size:22px;font-weight:600" { (fmt(Decimal::from(DAILY_RATE))) }
                    div style="font-size:12px;color:var(--tx-2);margin-top:6px" { (DAYS_LEFT) " días restantes" }
                }
            }

            // category cards
            div style="display:grid;grid-template-columns:repeat(3,1fr);gap:var(--gap)" {
                @for b in budgets {
                    @let p = pct_of(b.spent, b.budget);
                    @let over = p > 100;
                    @let near = (85..=100).contains(&p);
                    @let c = cat_by_key.get(b.cat.as_str());
                    @let border = if over { "color-mix(in oklab, var(--neg) 35%, var(--line))" } else { "var(--line)" };
                    div class="card" style=(format!("padding:var(--pad-card);border-color:{border}")) {
                        div style="display:flex;justify-content:space-between;align-items:flex-start;margin-bottom:16px" {
                            div style="display:flex;gap:11px;align-items:center" {
                                @if let Some(c) = c { (cat_dot(c, 36.0)) }
                                div {
                                    div style="font-size:14px;font-weight:600" { (c.map(|c| c.name.as_str()).unwrap_or(&b.cat)) }
                                    div class="num" style="font-size:11.5px;color:var(--tx-2);margin-top:2px" { (p) "% usado" }
                                }
                            }
                            @if over { (chip_colored("Excedido", "var(--neg)")) }
                            @else if near { (chip_colored("Cerca", "var(--warn)")) }
                        }
                        (progress(p as f64, c.map(|c| c.color.as_str()).unwrap_or("var(--accent)"), 8.0))
                        div style="display:flex;justify-content:space-between;margin-top:12px;font-size:13px" {
                            span class="num" style="font-weight:600" { (fmt(b.spent)) }
                            span class="num" style="color:var(--tx-2)" { "de " (fmt(b.budget)) }
                        }
                    }
                }
            }
        }
    }
}
