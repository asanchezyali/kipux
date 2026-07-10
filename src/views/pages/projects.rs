//! Global Projects screen, ported from `screens-projects.jsx::ProjectsScreen`.

use std::collections::HashMap;

use maud::{html, Markup};
use rust_decimal::Decimal;
use uuid::Uuid;

use crate::domain::models::{Member, ProjectCard};
use crate::domain::money::{fmt, fmt_k};
use crate::views::components::{avatar, chip_colored, kpi, progress, sparkline};

fn role_label(role: &str) -> &'static str {
    match role {
        "owner" => "Propietaria",
        "editor" => "Editor",
        "viewer" => "Lector",
        _ => role_fallback(),
    }
}
fn role_fallback() -> &'static str {
    "Miembro"
}

fn member_stack(members: &[Member], size: f64) -> Markup {
    html! {
        div style="display:flex" {
            @for (i, m) in members.iter().enumerate() {
                div style=(format!("margin-left:{}px", if i > 0 { -7 } else { 0 })) { (avatar(m, size)) }
            }
        }
    }
}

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

pub fn render(
    projects: &[ProjectCard],
    members: &HashMap<Uuid, Vec<Member>>,
    people_count: usize,
    current: Uuid,
    totals: (Decimal, Decimal, Decimal),
    base: &str,
) -> Markup {
    let (total_net, total_spent, total_budget) = totals;
    let spent_pct = pct_of(total_spent, total_budget);
    // Show the FX note only when projects actually span multiple currencies.
    let multi_currency = {
        let mut cs: Vec<&str> = projects.iter().map(|p| p.currency.as_str()).collect();
        cs.sort_unstable();
        cs.dedup();
        cs.len() > 1
    };
    let net_sub = if multi_currency {
        format!("convertido a {base}")
    } else {
        "todos los proyectos".to_string()
    };

    html! {
        div class="screen-enter" style="display:flex;flex-direction:column;gap:var(--gap)" {
            div style="display:flex;align-items:flex-end;justify-content:space-between;gap:16px" {
                div {
                    div class="eyebrow" style="margin-bottom:8px" { "Vista global · " (projects.len()) " proyectos" }
                    div style="font-size:24px;font-weight:600;letter-spacing:-0.02em" { "Tus proyectos" }
                }
                button class="btn btn-white" hx-get="/modals/new-project" hx-target="#modal-root" hx-swap="innerHTML" { "+ Nuevo proyecto" }
            }

            // aggregate KPIs (converted to the base currency)
            div style="display:grid;grid-template-columns:repeat(3,1fr);gap:var(--gap)" {
                (kpi("Patrimonio total", &fmt_k(total_net), &net_sub, true, &[22.0, 23.0, 24.5, 25.0, 25.8, 26.4], "var(--accent)"))
                (kpi("Gasto del mes", &fmt(total_spent), &format!("{spent_pct}% del presupuesto"), true, &[8.0, 9.0, 7.5, 8.5, 9.2, 9.0], "var(--c-amber)"))
                (kpi("Personas", &people_count.to_string(), "en 3 proyectos", true, &[1.0, 2.0, 2.0, 3.0, 3.0, 3.0], "var(--c-violet)"))
            }

            @if multi_currency {
                div style="font-size:11px;color:var(--tx-2);margin-top:-6px" {
                    "Los totales combinan monedas distintas convertidas a " (base)
                    " con las tasas de "  span class="num" { "fx_rates" } "."
                }
            }

            // project cards
            div style="display:grid;grid-template-columns:repeat(2,1fr);gap:var(--gap)" {
                @for p in projects {
                    @let pct = pct_of(p.spent, p.budget);
                    @let active = p.id == current;
                    @let border = if active { "var(--line-3)" } else { "var(--line)" };
                    @let spark: Vec<f64> = serde_json::from_str(&p.spark).unwrap_or_default();
                    @let spark_col = if p.delta_good { "var(--pos)" } else { "var(--neg)" };
                    @let empty: Vec<Member> = Vec::new();
                    @let mem = members.get(&p.id).unwrap_or(&empty);
                    a href=(format!("/projects/{}/select", p.id)) class="card" style=(format!("padding:var(--pad-card);text-align:left;border:1px solid {border};background:var(--surface-1);display:block")) {
                        div style="display:flex;align-items:center;gap:13px;margin-bottom:18px" {
                            div style=(format!("width:44px;height:44px;border-radius:12px;display:grid;place-items:center;font-size:22px;background:color-mix(in oklab, {c} 20%, var(--surface-2));border:1px solid color-mix(in oklab, {c} 34%, transparent)", c = p.color)) { (p.icon) }
                            div style="flex:1" {
                                div style="display:flex;align-items:center;gap:8px" {
                                    span style="font-size:16px;font-weight:600" { (p.name) }
                                    @if active { (chip_colored("Activo", "var(--accent)")) }
                                }
                                div style="font-size:11.5px;color:var(--tx-2);margin-top:3px" { (p.currency) " · " (role_label(&p.role)) }
                            }
                            (member_stack(mem, 24.0))
                        }
                        div style="display:flex;align-items:flex-end;justify-content:space-between;margin-bottom:14px" {
                            div {
                                div class="eyebrow" style="margin-bottom:6px" { "Balance" }
                                div class="num" style="font-size:24px;font-weight:600;letter-spacing:-0.02em" { (fmt(p.balance)) }
                            }
                            (sparkline(&spark, spark_col, 96.0, 34.0))
                        }
                        div style="display:flex;justify-content:space-between;font-size:11.5px;color:var(--tx-2);margin-bottom:7px" {
                            span { "Presupuesto del mes" }
                            span class="num" style=(format!("color:{}", if pct > 100 { "var(--neg)" } else { "var(--tx-1)" })) { (pct) "%" }
                        }
                        (progress(pct as f64, &p.color, 7.0))
                    }
                }

                // create card
                div hx-get="/modals/new-project" hx-target="#modal-root" hx-swap="innerHTML" style="min-height:220px;border-radius:var(--r);border:1.5px dashed var(--line-2);background:transparent;color:var(--tx-2);display:flex;flex-direction:column;align-items:center;justify-content:center;gap:12px;cursor:pointer" {
                    div style="width:44px;height:44px;border-radius:12px;border:1px solid var(--line-2);display:grid;place-items:center;font-size:24px;font-weight:300" { "+" }
                    div style="font-size:14px;font-weight:600" { "Crear proyecto" }
                    div style="font-size:12px;max-width:200px;text-align:center;line-height:1.4" { "Hogar, un viaje, un negocio… cada uno con sus cuentas y colaboradores." }
                }
            }
        }
    }
}
