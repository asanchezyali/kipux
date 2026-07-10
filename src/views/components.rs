//! Reusable UI + inline-SVG chart components, ported from the prototype's
//! `ui.jsx`. Visual identity comes from the ported design-system classes plus
//! the same inline pixel values the prototype used.

use std::f64::consts::PI;
use std::sync::atomic::{AtomicUsize, Ordering};

use maud::{html, Markup};
use rust_decimal::Decimal;

use crate::domain::models::{Account, Category, Member, Tx};
use crate::domain::money;

static ID_SEQ: AtomicUsize = AtomicUsize::new(0);
fn next_id(prefix: &str) -> String {
    format!("{prefix}{}", ID_SEQ.fetch_add(1, Ordering::Relaxed))
}

/// Money value with +/- sign and pos/neg coloring (prototype `Money`).
pub fn money_span(n: Decimal) -> Markup {
    let cls = if n.is_sign_negative() && !n.is_zero() {
        "neg"
    } else if n > Decimal::ZERO {
        "pos"
    } else {
        ""
    };
    let sign = if n > Decimal::ZERO { "+" } else { "" };
    html! { span class={ "num " (cls) } { (sign) (money::fmt(n)) } }
}

/// Rounded category tile with icon (prototype `CatDot`).
pub fn cat_dot(c: &Category, size: f64) -> Markup {
    let style = format!(
        "width:{size}px;height:{size}px;border-radius:30%;flex:none;display:grid;\
         place-items:center;font-size:{fs}px;\
         background:color-mix(in oklab, {col} 18%, var(--surface-2));\
         border:1px solid color-mix(in oklab, {col} 35%, transparent)",
        fs = size * 0.5,
        col = c.color,
    );
    html! { div style=(style) { (c.icon) } }
}

/// Circular member avatar (prototype `Avatar`).
pub fn avatar(m: &Member, size: f64) -> Markup {
    let style = format!(
        "width:{size}px;height:{size}px;border-radius:50%;flex:none;display:grid;\
         place-items:center;font-weight:700;font-size:{fs}px;color:#0b0b0d;\
         background:{col};border:1.5px solid var(--bg)",
        fs = size * 0.4,
        col = m.color,
    );
    html! { div title=(m.name) style=(style) { (m.initials) } }
}

/// Colored chip with leading dot (prototype `Chip` with color).
pub fn chip_colored(text: &str, color: &str) -> Markup {
    let style = format!("border-color:color-mix(in oklab, {color} 40%, transparent);color:{color}");
    html! {
        span class="chip" style=(style) {
            span class="dot" style=(format!("background:{color}")) {}
            (text)
        }
    }
}

/// Source badge for a transaction (prototype `FlagBadge`).
pub fn flag_badge(flag: &str) -> Markup {
    let (t, i, c) = match flag {
        "voz" => ("Voz", "🎙", "var(--c-violet)"),
        "recibo" => ("Recibo", "📸", "var(--c-teal)"),
        "recurrente" => ("Recurrente", "↻", "var(--c-blue)"),
        _ => return html! {},
    };
    let style = format!(
        "font-size:10.5px;padding:2px 7px;border-color:color-mix(in oklab, {c} 38%, transparent);color:{c}"
    );
    html! {
        span class="chip" style=(style) {
            span style="font-size:10px" { (i) }
            (t)
        }
    }
}

/// Budget progress bar (prototype `Progress`).
pub fn progress(pct: f64, color: &str, h: f64) -> Markup {
    let over = pct > 100.0;
    let inner = if over { "var(--neg)" } else { color };
    let w = pct.min(100.0);
    html! {
        div style=(format!("height:{h}px;border-radius:99px;background:var(--surface-3);overflow:hidden")) {
            div style=(format!("width:{w}%;height:100%;border-radius:99px;background:{inner}")) {}
        }
    }
}

/// SVG sparkline with gradient fill (prototype `Sparkline`).
pub fn sparkline(data: &[f64], color: &str, w: f64, h: f64) -> Markup {
    let min = data.iter().cloned().fold(f64::INFINITY, f64::min);
    let max = data.iter().cloned().fold(f64::NEG_INFINITY, f64::max);
    let rng = if (max - min).abs() < f64::EPSILON {
        1.0
    } else {
        max - min
    };
    let n = data.len();
    let pts: Vec<(f64, f64)> = data
        .iter()
        .enumerate()
        .map(|(i, v)| {
            let x = (i as f64 / (n - 1) as f64) * w;
            let y = h - 2.0 - ((v - min) / rng) * (h - 4.0);
            (x, y)
        })
        .collect();
    let mut line = String::new();
    for (i, (x, y)) in pts.iter().enumerate() {
        line.push_str(&format!(
            "{}{:.1},{:.1} ",
            if i > 0 { "L" } else { "M" },
            x,
            y
        ));
    }
    let line = line.trim().to_string();
    let area = format!("{line} L{w},{h} L0,{h} Z");
    let id = next_id("sg");
    let (lx, ly) = pts[pts.len() - 1];
    html! {
        svg width=(w) height=(h) style="display:block;overflow:visible" {
            defs {
                linearGradient id=(id) x1="0" y1="0" x2="0" y2="1" {
                    stop offset="0" stop-color=(color) stop-opacity="0.28" {}
                    stop offset="1" stop-color=(color) stop-opacity="0" {}
                }
            }
            path d=(area) fill=(format!("url(#{id})")) {}
            path d=(line) fill="none" stroke=(color) stroke-width="1.6" stroke-linecap="round" stroke-linejoin="round" {}
            circle cx=(format!("{lx:.1}")) cy=(format!("{ly:.1}")) r="2.4" fill=(color) {}
        }
    }
}

/// KPI card (prototype `Kpi`).
pub fn kpi(
    label: &str,
    value: &str,
    delta: &str,
    delta_good: bool,
    spark: &[f64],
    spark_color: &str,
) -> Markup {
    let (arrow, color) = if delta_good {
        ("↑", "var(--pos)")
    } else {
        ("↓", "var(--neg)")
    };
    html! {
        div class="card" style="padding:var(--pad-card);display:flex;flex-direction:column;gap:10px;min-width:0" {
            div class="eyebrow" { (label) }
            div class="num" style="font-size:26px;font-weight:600;letter-spacing:-0.02em" { (value) }
            div style="display:flex;align-items:center;justify-content:space-between;gap:8px" {
                span class="num" style=(format!("font-size:12px;font-weight:600;color:{color}")) {
                    (arrow) " " (delta)
                }
                (sparkline(spark, spark_color, 84.0, 26.0))
            }
        }
    }
}

fn bar(v: f64, max: f64, color: &str) -> Markup {
    let pct = if max > 0.0 { v / max * 100.0 } else { 0.0 };
    html! {
        div style=(format!(
            "position:relative;width:16px;height:{pct}%;border-radius:5px 5px 2px 2px;\
             background:color-mix(in oklab, {color} 78%, transparent)"
        )) {}
    }
}

/// Two-series (income/expense) bar chart (prototype `BarChart`).
pub fn bar_chart(data: &[crate::domain::dashboard::TrendPoint], h: f64) -> Markup {
    let max = data
        .iter()
        .flat_map(|d| [d.gasto, d.ingreso])
        .max()
        .unwrap_or(1) as f64;
    html! {
        div style=(format!("display:flex;align-items:flex-end;gap:0;height:{h}px;padding-top:8px")) {
            @for d in data {
                div style="flex:1;display:flex;flex-direction:column;align-items:center;gap:8px;height:100%" {
                    div style="flex:1;display:flex;align-items:flex-end;gap:5px;width:100%;justify-content:center" {
                        (bar(d.ingreso as f64, max, "var(--accent)"))
                        (bar(d.gasto as f64, max, "var(--c-amber)"))
                    }
                    div style="font-size:11px;color:var(--tx-2)" { (d.m) }
                }
            }
        }
    }
}

pub struct DonutSeg {
    pub value: f64,
    pub color: String,
}

/// SVG donut (prototype `Donut`).
pub fn donut(segments: &[DonutSeg], size: f64, thick: f64, center: Markup) -> Markup {
    let total: f64 = segments.iter().map(|s| s.value).sum();
    let r = (size - thick) / 2.0;
    let circ = 2.0 * PI * r;
    let mut acc = 0.0f64;
    let arcs: Vec<(String, f64, String)> = segments
        .iter()
        .map(|s| {
            let frac = if total > 0.0 { s.value / total } else { 0.0 };
            let dash = format!("{} {}", frac * circ, circ);
            let off = -acc * circ;
            acc += frac;
            (dash, off, s.color.clone())
        })
        .collect();
    html! {
        div style=(format!("position:relative;width:{size}px;height:{size}px;flex:none")) {
            svg width=(size) height=(size) style="transform:rotate(-90deg)" {
                circle cx=(size / 2.0) cy=(size / 2.0) r=(r) fill="none" stroke="var(--surface-2)" stroke-width=(thick) {}
                @for (dash, off, color) in &arcs {
                    circle cx=(size / 2.0) cy=(size / 2.0) r=(r) fill="none"
                        stroke=(color) stroke-width=(thick)
                        stroke-dasharray=(dash) stroke-dashoffset=(off) stroke-linecap="butt" {}
                }
            }
            div style="position:absolute;inset:0;display:grid;place-items:center;text-align:center" { (center) }
        }
    }
}

/// Small segmented control (prototype `Segmented small`). Static (no JS) for now.
pub fn segmented(options: &[&str], value: &str) -> Markup {
    html! {
        div style="display:inline-flex;padding:3px;gap:2px;background:var(--surface-0);border:1px solid var(--line);border-radius:999px" {
            @for o in options {
                @let active = *o == value;
                @let bg = if active { "var(--surface-3)" } else { "transparent" };
                @let col = if active { "var(--tx-0)" } else { "var(--tx-2)" };
                button style=(format!(
                    "border:none;cursor:pointer;border-radius:999px;padding:5px 11px;\
                     font-size:12px;font-weight:600;background:{bg};color:{col}"
                )) { (o) }
            }
        }
    }
}

/// Dismissible overspend toast (swapped into `#toast-root` via SSE).
pub fn toast(msg: &str) -> Markup {
    html! {
        div class="screen-enter" style="background:var(--surface-2);border:1px solid color-mix(in oklab, var(--neg) 40%, var(--line));border-left:3px solid var(--neg);border-radius:10px;padding:12px 14px;box-shadow:0 12px 40px -12px rgba(0,0,0,0.85);display:flex;gap:10px;align-items:flex-start;max-width:340px" {
            div style="font-size:16px" { "⚠️" }
            div style="flex:1;font-size:12.5px;color:var(--tx-1);line-height:1.45" { (msg) }
            button type="button" onclick="document.getElementById('toast-root').innerHTML=''"
                style="background:none;border:none;color:var(--tx-2);cursor:pointer;font-size:14px" { "✕" }
        }
    }
}

/// Neutral tile for transfers (no category).
pub fn transfer_dot(size: f64) -> Markup {
    let style = format!(
        "width:{size}px;height:{size}px;border-radius:30%;flex:none;display:grid;place-items:center;\
         font-size:{fs}px;background:var(--surface-2);border:1px solid var(--line-2);color:var(--tx-1)",
        fs = size * 0.5,
    );
    html! { div style=(style) { "↔" } }
}

/// Neutral amount for a transfer (magnitude, no +/- coloring).
pub fn transfer_amount(n: Decimal) -> Markup {
    html! { span class="num" style="color:var(--tx-1)" { "↔ " (money::fmt(n.abs())) } }
}

/// Transaction row (prototype `TxRow`). `compact` hides the member avatar.
/// `cat` is `None` for transfers.
pub fn tx_row(t: &Tx, cat: Option<&Category>, acc: &Account, compact: bool, last: bool) -> Markup {
    let pad = if compact { "9px 0" } else { "12px 4px" };
    let border = if last {
        "none"
    } else {
        "1px solid var(--line)"
    };
    let dot = if compact { 30.0 } else { 34.0 };
    html! {
        div style=(format!("display:flex;align-items:center;gap:12px;padding:{pad};border-bottom:{border}")) {
            @match cat {
                Some(c) => (cat_dot(c, dot)),
                None => (transfer_dot(dot)),
            }
            div style="flex:1;min-width:0" {
                div style="font-size:13.5px;font-weight:500;white-space:nowrap;overflow:hidden;text-overflow:ellipsis" { (t.descr) }
                div style="display:flex;align-items:center;gap:8px;margin-top:3px;font-size:11.5px;color:var(--tx-2)" {
                    span { (acc.icon) " " (acc.name) }
                    span { "·" }
                    span { (t.occurred_label) }
                    @if let Some(f) = &t.flag { (flag_badge(f)) }
                }
            }
            @match cat {
                Some(_) => (money_span(t.amount)),
                None => (transfer_amount(t.amount)),
            }
        }
    }
}

/// Section header with eyebrow + title and an optional right slot (prototype `SectionHead`).
pub fn section_head(eyebrow: &str, title: &str, right: Markup) -> Markup {
    html! {
        div style="display:flex;align-items:flex-end;justify-content:space-between;gap:16px;margin-bottom:18px" {
            div {
                @if !eyebrow.is_empty() {
                    div class="eyebrow" style="margin-bottom:8px" { (eyebrow) }
                }
                div style="font-size:22px;font-weight:600;letter-spacing:-0.02em" { (title) }
            }
            (right)
        }
    }
}

/// Two-series area chart with gradient fills (prototype `AreaChart`).
/// Series 0 = `aportes` (faint), series 1 = `valor`.
pub fn area_chart(
    data: &[crate::domain::investments::InvPoint],
    color0: &str,
    color1: &str,
    h: f64,
) -> Markup {
    let (w, pl, pr, pt, pb) = (560.0f64, 6.0f64, 6.0f64, 10.0f64, 24.0f64);
    let max = data
        .iter()
        .flat_map(|d| [d.aportes, d.valor])
        .fold(0.0f64, f64::max)
        * 1.1;
    let n = data.len();
    let x = |i: usize| pl + (i as f64 / (n - 1) as f64) * (w - pl - pr);
    let y = |v: f64| pt + (1.0 - v / max) * (h - pt - pb);

    let path =
        |get: &dyn Fn(&crate::domain::investments::InvPoint) -> f64, close: bool| -> String {
            let mut p = String::new();
            for (i, d) in data.iter().enumerate() {
                p.push_str(&format!(
                    "{}{:.1},{:.1} ",
                    if i > 0 { "L" } else { "M" },
                    x(i),
                    y(get(d))
                ));
            }
            let mut p = p.trim().to_string();
            if close {
                p.push_str(&format!(
                    " L{:.1},{:.1} L{:.1},{:.1} Z",
                    x(n - 1),
                    h - pb,
                    x(0),
                    h - pb
                ));
            }
            p
        };

    let grid: Vec<f64> = [0.25, 0.5, 0.75, 1.0]
        .iter()
        .map(|f| pt + f * (h - pt - pb))
        .collect();
    let id0 = next_id("ag");
    let id1 = next_id("ag");

    html! {
        svg viewBox=(format!("0 0 {w} {h}")) width="100%" height=(h) style="display:block" {
            defs {
                linearGradient id=(id0) x1="0" y1="0" x2="0" y2="1" {
                    stop offset="0" stop-color=(color0) stop-opacity="0.06" {}
                    stop offset="1" stop-color=(color0) stop-opacity="0" {}
                }
                linearGradient id=(id1) x1="0" y1="0" x2="0" y2="1" {
                    stop offset="0" stop-color=(color1) stop-opacity="0.22" {}
                    stop offset="1" stop-color=(color1) stop-opacity="0" {}
                }
            }
            @for gy in &grid {
                line x1=(pl) x2=(w - pr) y1=(format!("{gy:.1}")) y2=(format!("{gy:.1}")) stroke="var(--line)" stroke-width="1" {}
            }
            path d=(path(&|d| d.aportes, true)) fill=(format!("url(#{id0})")) {}
            path d=(path(&|d| d.valor, true)) fill=(format!("url(#{id1})")) {}
            path d=(path(&|d| d.aportes, false)) fill="none" stroke=(color0) stroke-width="2" stroke-linejoin="round" stroke-linecap="round" {}
            path d=(path(&|d| d.valor, false)) fill="none" stroke=(color1) stroke-width="2" stroke-linejoin="round" stroke-linecap="round" {}
            @for (i, d) in data.iter().enumerate() {
                text x=(format!("{:.1}", x(i))) y=(format!("{:.1}", h - 7.0)) fill="var(--tx-2)" font-size="10.5" text-anchor="middle" font-family="var(--font-ui)" { (d.m) }
            }
        }
    }
}
