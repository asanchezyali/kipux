//! Transactions screen, ported from `screens-desktop.jsx::Transactions`.
//! Filtering is real: the filter form issues `hx-get /transactions` and the
//! server swaps back just the `#tx-table` fragment.

use std::collections::HashMap;

use maud::{html, Markup};
use uuid::Uuid;

use crate::domain::models::{Account, Category, Member, Project, Tx};
use crate::views::components::{
    avatar, cat_dot, flag_badge, money_span, section_head, transfer_amount, transfer_dot,
};

const COLS: &str = "1.8fr 1fr 1fr 0.8fr 1fr";

/// A single transaction grid row (also emitted live over SSE).
pub fn row(t: &Tx, cat: Option<&Category>, acc: Option<&Account>, mem: Option<&Member>) -> Markup {
    html! {
        div style=(format!("display:grid;grid-template-columns:{COLS};gap:12px;padding:13px 18px;align-items:center;border-bottom:1px solid var(--line)")) {
            div style="display:flex;align-items:center;gap:11px;min-width:0" {
                @match cat { Some(c) => (cat_dot(c, 32.0)), None => (transfer_dot(32.0)) }
                div style="min-width:0" {
                    div style="font-size:13.5px;font-weight:500;white-space:nowrap;overflow:hidden;text-overflow:ellipsis" { (t.descr) }
                    div style="display:flex;gap:6px;margin-top:3px;align-items:center" {
                        span style="font-size:11px;color:var(--tx-2)" { (cat.map(|c| c.name.as_str()).unwrap_or("Transferencia")) }
                        @if let Some(f) = &t.flag { (flag_badge(f)) }
                    }
                }
            }
            div style="font-size:12.5px;color:var(--tx-1)" { @if let Some(a) = acc { (a.icon) " " (a.name) } }
            div style="display:flex;align-items:center;gap:7px" {
                @if let Some(m) = mem { (avatar(m, 22.0)) span style="font-size:12.5px;color:var(--tx-1)" { (m.name) } }
            }
            div class="num" style="font-size:12px;color:var(--tx-2)" { (t.occurred_label) }
            div style="text-align:right" {
                @match cat { Some(_) => (money_span(t.amount)), None => (transfer_amount(t.amount)) }
            }
        }
    }
}

/// Render one row from raw slices (used by the SSE emitter).
pub fn row_from(
    t: &Tx,
    categories: &[Category],
    accounts: &[Account],
    members: &[Member],
) -> Markup {
    let cat = t
        .cat
        .as_deref()
        .and_then(|k| categories.iter().find(|c| c.key == k));
    let acc = accounts.iter().find(|a| a.id == t.account_id);
    let mem = members.iter().find(|m| m.id == t.who);
    row(t, cat, acc, mem)
}

/// The `#tx-table` fragment — returned on its own for HTMX filter swaps.
/// `#tx-rows` is the live-append target for SSE `tx-added` events.
pub fn table(
    categories: &[Category],
    accounts: &[Account],
    members: &[Member],
    txs: &[Tx],
) -> Markup {
    let cat_by_key: HashMap<&str, &Category> =
        categories.iter().map(|c| (c.key.as_str(), c)).collect();
    let acc_by_id: HashMap<Uuid, &Account> = accounts.iter().map(|a| (a.id, a)).collect();
    let mem_by_id: HashMap<Uuid, &Member> = members.iter().map(|m| (m.id, m)).collect();

    html! {
        div id="tx-table" class="card" style="overflow:hidden" {
            div style=(format!("display:grid;grid-template-columns:{COLS};gap:12px;padding:12px 18px;border-bottom:1px solid var(--line);font-size:10.5px;letter-spacing:0.12em;text-transform:uppercase;color:var(--tx-2);font-weight:600")) {
                span { "Concepto" }
                span { "Cuenta" }
                span { "Persona" }
                span { "Fecha" }
                span style="text-align:right" { "Monto" }
            }
            div id="tx-rows" sse-swap="tx-added" hx-swap="afterbegin" {
                @if txs.is_empty() {
                    div style="padding:40px;text-align:center;color:var(--tx-2);font-size:13px" { "Sin resultados" }
                }
                @for t in txs {
                    @let cat = t.cat.as_deref().and_then(|k| cat_by_key.get(k)).copied();
                    (row(t, cat, acc_by_id.get(&t.account_id).copied(), mem_by_id.get(&t.who).copied()))
                }
            }
        }
    }
}

fn filters(
    categories: &[Category],
    members: &[Member],
    q: &str,
    cat: &str,
    member: &str,
) -> Markup {
    let select = "background:var(--surface-0);color:var(--tx-1);border:1px solid var(--line);border-radius:9px;padding:9px 12px;font-size:13px;font-family:var(--font-ui);cursor:pointer";
    html! {
        form hx-get="/transactions" hx-target="#tx-table" hx-swap="outerHTML"
            hx-trigger="input changed delay:300ms, change"
            style="display:flex;gap:10px;margin-bottom:16px;flex-wrap:wrap" {
            div style="position:relative;flex:1;min-width:200px" {
                span style="position:absolute;left:12px;top:50%;transform:translateY(-50%);color:var(--tx-3);font-size:13px" { "🔍" }
                input name="q" value=(q) placeholder="Buscar descripción…" autocomplete="off"
                    style="width:100%;background:var(--surface-0);color:var(--tx-0);border:1px solid var(--line);border-radius:9px;padding:9px 12px 9px 34px;font-size:13px;font-family:var(--font-ui);outline:none";
            }
            select name="cat" style=(select) {
                option value="Todas" selected[cat.is_empty() || cat == "Todas"] { "Todas" }
                @for c in categories {
                    option value=(c.name) selected[cat == c.name] { (c.name) }
                }
            }
            select name="member" style=(select) {
                option value="Todos" selected[member.is_empty() || member == "Todos"] { "Todos" }
                @for m in members {
                    option value=(m.id.to_string()) selected[member == m.id.to_string()] { (m.name) }
                }
            }
        }
    }
}

#[allow(clippy::too_many_arguments)]
pub fn page(
    project: &Project,
    count: i64,
    categories: &[Category],
    accounts: &[Account],
    members: &[Member],
    txs: &[Tx],
    q: &str,
    cat: &str,
    member: &str,
) -> Markup {
    html! {
        div class="screen-enter" {
            (section_head(
                &format!("{} · {} movimientos", project.name, count),
                "Transacciones",
                html! {
                    div style="display:flex;gap:10px" {
                        button class="btn btn-ghost" { "⬇ Exportar CSV" }
                        button class="btn btn-white" hx-get="/modals/quick-add" hx-target="#modal-root" hx-swap="innerHTML" { "+ Nueva" }
                    }
                },
            ))
            (filters(categories, members, q, cat, member))
            (table(categories, accounts, members, txs))
        }
    }
}
