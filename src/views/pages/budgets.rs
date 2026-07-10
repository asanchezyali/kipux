//! Budgets screen — spent is computed from real transactions; status per SDD §5.2
//! (ok <80%, warning 80–100%, over >100%). Editors can add/remove budgets.

use std::collections::HashMap;

use maud::{html, Markup};
use rust_decimal::Decimal;

use crate::domain::models::{Budget, Category};
use crate::domain::money::fmt;
use crate::views::components::{cat_dot, chip_colored, progress, section_head};

const INPUT: &str = "background:var(--surface-0);color:var(--tx-0);border:1px solid var(--line);border-radius:9px;padding:10px 12px;font-size:14px;font-family:var(--font-ui);outline:none;width:100%";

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

fn add_form(csrf: &str, categories: &[Category], budgeted: &HashMap<&str, ()>) -> Markup {
    // Only offer expense categories that don't already have a budget.
    let available: Vec<&Category> = categories
        .iter()
        .filter(|c| c.kind == "expense" && !budgeted.contains_key(c.key.as_str()))
        .collect();
    html! {
        form method="post" action="/budgets" class="card" style="padding:var(--pad-card);margin-bottom:var(--gap);display:grid;grid-template-columns:2fr 1fr 1fr auto;gap:12px;align-items:end" {
            input type="hidden" name="csrf" value=(csrf);
            div style="display:flex;flex-direction:column;gap:6px" {
                span class="eyebrow" { "Categoría" }
                select name="cat" style=(format!("{INPUT};cursor:pointer")) {
                    @if available.is_empty() {
                        option value="" { "Todas tienen presupuesto" }
                    }
                    @for c in &available { option value=(c.key) { (c.icon) " " (c.name) } }
                }
            }
            div style="display:flex;flex-direction:column;gap:6px" {
                span class="eyebrow" { "Monto" }
                input name="amount" value="0" inputmode="numeric" style=(format!("{INPUT};font-family:var(--font-num)"));
            }
            div style="display:flex;flex-direction:column;gap:6px" {
                span class="eyebrow" { "Período" }
                select name="period" style=(format!("{INPUT};cursor:pointer")) {
                    option value="monthly" { "Mensual" }
                    option value="weekly" { "Semanal" }
                    option value="yearly" { "Anual" }
                }
            }
            button type="submit" class="btn btn-white" style="height:40px" { "Guardar" }
        }
    }
}

pub fn render(csrf: &str, categories: &[Category], budgets: &[Budget], can_edit: bool) -> Markup {
    let cat_by_key: HashMap<&str, &Category> =
        categories.iter().map(|c| (c.key.as_str(), c)).collect();
    let budgeted: HashMap<&str, ()> = budgets.iter().map(|b| (b.cat.as_str(), ())).collect();

    let total_budget: Decimal = budgets.iter().map(|b| b.budget).sum();
    let total_spent: Decimal = budgets.iter().map(|b| b.spent).sum();
    let pct = pct_of(total_spent, total_budget);
    let available = total_budget - total_spent;
    let over_count = budgets
        .iter()
        .filter(|b| pct_of(b.spent, b.budget) > 100)
        .count();

    html! {
        div class="screen-enter" {
            (section_head(
                "Presupuesto vs gasto real",
                "Presupuestos",
                html! {},
            ))

            // overview (real)
            div class="card" style="padding:26px var(--pad-card);margin-bottom:var(--gap);display:grid;grid-template-columns:1.2fr 1fr 1fr;gap:28px;align-items:center" {
                div {
                    div class="eyebrow" style="margin-bottom:10px" { "Gastado" }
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
                    div class="eyebrow" style="margin-bottom:8px" { "Presupuesto total" }
                    div class="num" style="font-size:22px;font-weight:600" { (fmt(total_budget)) }
                    div style="font-size:12px;color:var(--tx-2);margin-top:6px" { (budgets.len()) " categorías" }
                }
                div style="border-left:1px solid var(--line);padding-left:28px" {
                    div class="eyebrow" style="margin-bottom:8px" { "Estado" }
                    @if over_count == 0 {
                        div class="num" style="font-size:22px;font-weight:600;color:var(--pos)" { "En regla" }
                        div style="font-size:12px;color:var(--tx-2);margin-top:6px" { "Ninguna excedida" }
                    } @else {
                        div class="num" style="font-size:22px;font-weight:600;color:var(--neg)" { (over_count) }
                        div style="font-size:12px;color:var(--neg);margin-top:6px" { "categorías excedidas" }
                    }
                }
            }

            @if can_edit { (add_form(csrf, categories, &budgeted)) }

            // category cards (real spent + status)
            @if budgets.is_empty() {
                div class="card" style="padding:40px;text-align:center;color:var(--tx-2);font-size:13px" { "Aún no hay presupuestos. Agrega uno arriba." }
            }
            div style="display:grid;grid-template-columns:repeat(3,1fr);gap:var(--gap)" {
                @for b in budgets {
                    @let p = pct_of(b.spent, b.budget);
                    @let over = p > 100;
                    @let warning = (80..=100).contains(&p);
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
                            div style="display:flex;gap:8px;align-items:center" {
                                @if over { (chip_colored("Excedido", "var(--neg)")) }
                                @else if warning { (chip_colored("Cerca", "var(--warn)")) }
                                @if can_edit {
                                    form method="post" action=(format!("/budgets/{}/delete", b.cat)) style="margin:0" {
                                        input type="hidden" name="csrf" value=(csrf);
                                        button type="submit" class="btn btn-ghost" style="font-size:11px;padding:5px 8px" title="Quitar presupuesto" { "✕" }
                                    }
                                }
                            }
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
