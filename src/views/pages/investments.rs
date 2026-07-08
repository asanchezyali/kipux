//! Investments screen, ported from `screens-invest.jsx::Investments`.
//! (The Monthly Review modal is an interactive follow-up.)

use maud::{html, Markup};
use rust_decimal::prelude::ToPrimitive;
use rust_decimal::Decimal;

use crate::domain::investments::{asset_color, asset_label, inv_series};
use crate::domain::models::Investment;
use crate::domain::money::{fmt, fmt_k};
use crate::views::components::{area_chart, donut, kpi, section_head, DonutSeg};

fn f64_of(d: Decimal) -> f64 {
    d.to_f64().unwrap_or(0.0)
}

pub fn render(investments: &[Investment]) -> Markup {
    let total_value: Decimal = investments.iter().map(|x| x.value).sum();
    let total_basis: Decimal = investments.iter().map(|x| x.basis).sum();
    let gain = total_value - total_basis;
    let roi = if total_basis.is_zero() {
        0.0
    } else {
        f64_of(gain) / f64_of(total_basis) * 100.0
    };

    // Value per asset type, first-seen order (prototype `byType`).
    let mut by_type: Vec<(String, f64)> = Vec::new();
    for x in investments {
        if let Some(e) = by_type.iter_mut().find(|(k, _)| *k == x.asset_type) {
            e.1 += f64_of(x.value);
        } else {
            by_type.push((x.asset_type.clone(), f64_of(x.value)));
        }
    }
    let donut_segs: Vec<DonutSeg> = by_type
        .iter()
        .map(|(k, v)| DonutSeg {
            value: *v,
            color: asset_color(k).to_string(),
        })
        .collect();
    let total_value_f = f64_of(total_value);

    let cols = "1.6fr 1fr 1fr 1fr 0.9fr";

    html! {
        div class="screen-enter" style="display:flex;flex-direction:column;gap:var(--gap)" {
            (section_head("Hogar · 4 posiciones", "Inversiones", html! {
                div style="display:flex;gap:10px" {
                    button class="btn btn-ghost" { "📅 Monthly Review" }
                    a class="btn btn-white" href="#" { "+ Posición" }
                }
            }))

            // KPIs
            div style="display:grid;grid-template-columns:repeat(4,1fr);gap:var(--gap)" {
                (kpi("Valor de mercado", &fmt_k(total_value), "hoy", true, &[14.0, 16.9, 19.4, 21.2, 24.1, 26.2], "var(--accent)"))
                (kpi("Aportes (cost basis)", &fmt_k(total_basis), "acumulado", true, &[14.0, 16.5, 18.5, 20.0, 22.5, 22.5], "var(--tx-2)"))
                (kpi("Ganancia", &fmt(gain), &format!("+{roi:.1}% ROI"), true, &[0.0, 0.4, 0.9, 1.2, 1.6, 3.7], "var(--pos)"))
                (kpi("XIRR (anualizado)", "18,4%", "vs SPY 12,1%", true, &[8.0, 11.0, 14.0, 15.0, 17.0, 18.4], "var(--c-violet)"))
            }

            // area + donut
            div style="display:grid;grid-template-columns:1.7fr 1fr;gap:var(--gap)" {
                div class="card" style="padding:var(--pad-card)" {
                    div style="display:flex;justify-content:space-between;align-items:center;margin-bottom:10px" {
                        div {
                            div class="eyebrow" style="margin-bottom:6px" { "Últimos 7 meses" }
                            div style="font-size:17px;font-weight:600" { "Aportes vs valor de mercado" }
                        }
                        div style="display:flex;gap:14px;font-size:12px;color:var(--tx-1)" {
                            span style="display:flex;align-items:center;gap:6px" { span class="dot" style="background:var(--pos)" {} "Valor" }
                            span style="display:flex;align-items:center;gap:6px" { span class="dot" style="background:var(--tx-2)" {} "Aportes" }
                        }
                    }
                    (area_chart(&inv_series(), "var(--tx-2)", "var(--pos)", 210.0))
                }

                div class="card" style="padding:var(--pad-card)" {
                    div class="eyebrow" style="margin-bottom:6px" { "Diversificación" }
                    div style="font-size:17px;font-weight:600;margin-bottom:16px" { "Por tipo de activo" }
                    div style="display:flex;flex-direction:column;align-items:center;gap:18px" {
                        (donut(&donut_segs, 158.0, 22.0, html! {
                            div {
                                div class="num" style="font-size:16px;font-weight:600" { (fmt_k(total_value)) }
                                div style="font-size:10px;color:var(--tx-2)" { "total" }
                            }
                        }))
                        div style="display:grid;grid-template-columns:1fr 1fr;gap:10px 18px;width:100%" {
                            @for (k, v) in &by_type {
                                @let pct = (v / total_value_f * 100.0).round() as i64;
                                div style="display:flex;align-items:center;gap:8px;font-size:12px" {
                                    span class="dot" style=(format!("background:{}", asset_color(k))) {}
                                    span style="color:var(--tx-1);flex:1" { (asset_label(k)) }
                                    span class="num" style="color:var(--tx-2);font-size:11.5px" { (pct) "%" }
                                }
                            }
                        }
                    }
                }
            }

            // positions table
            div class="card" style="overflow:hidden" {
                div style=(format!("display:grid;grid-template-columns:{cols};gap:12px;padding:12px 18px;border-bottom:1px solid var(--line);font-size:10.5px;letter-spacing:0.12em;text-transform:uppercase;color:var(--tx-2);font-weight:600")) {
                    span { "Posición" }
                    span { "Aportes" }
                    span { "Valor hoy" }
                    span { "Ganancia" }
                    span style="text-align:right" { "ROI" }
                }
                @for (i, x) in investments.iter().enumerate() {
                    @let g = x.value - x.basis;
                    @let r = if x.basis.is_zero() { 0.0 } else { f64_of(g) / f64_of(x.basis) * 100.0 };
                    @let col = asset_color(&x.asset_type);
                    @let border = if i == investments.len() - 1 { "none" } else { "1px solid var(--line)" };
                    @let gain_col = if g >= Decimal::ZERO { "var(--pos)" } else { "var(--neg)" };
                    @let roi_col = if r >= 0.0 { "var(--pos)" } else { "var(--neg)" };
                    div style=(format!("display:grid;grid-template-columns:{cols};gap:12px;padding:14px 18px;align-items:center;border-bottom:{border}")) {
                        div style="display:flex;align-items:center;gap:12px" {
                            div style=(format!("width:36px;height:36px;border-radius:10px;display:grid;place-items:center;font-size:18px;background:color-mix(in oklab, {col} 16%, var(--surface-2));border:1px solid color-mix(in oklab, {col} 32%, transparent)")) { (x.icon) }
                            div {
                                div style="font-size:14px;font-weight:600" { (x.name) }
                                div style="font-size:11.5px;color:var(--tx-2);margin-top:2px;display:flex;gap:6px;align-items:center" {
                                    (x.platform)
                                    @if x.src == "manual" { span style="color:var(--warn)" { "· manual" } }
                                    @else if x.src == "auto" { span style="color:var(--pos)" { "· auto" } }
                                }
                            }
                        }
                        div class="num" style="font-size:13px;color:var(--tx-1)" { (fmt(x.basis)) }
                        div class="num" style="font-size:13px;font-weight:600" { (fmt(x.value)) }
                        div class="num" style=(format!("font-size:13px;color:{gain_col}")) { @if g >= Decimal::ZERO { "+" } (fmt(g)) }
                        div style="text-align:right" {
                            span class="chip num" style=(format!("color:{roi_col};border-color:color-mix(in oklab, {roi_col} 35%, transparent)")) {
                                @if r >= 0.0 { "↑ " } @else { "↓ " } (format!("{:.1}", r.abs())) "%"
                            }
                        }
                    }
                }
            }
        }
    }
}
