//! Transactions screen, ported from `screens-desktop.jsx::Transactions`.
//! Filters are rendered as static controls for now; live filtering arrives with
//! the HTMX phase.

use std::collections::HashMap;

use maud::{html, Markup};
use uuid::Uuid;

use crate::domain::models::{Account, Category, Member, Project, Tx};
use crate::views::components::{avatar, cat_dot, flag_badge, money_span, section_head};

fn select_control(children: Markup) -> Markup {
    html! {
        select style="background:var(--surface-0);color:var(--tx-1);border:1px solid var(--line);border-radius:9px;padding:9px 12px;font-size:13px;font-family:var(--font-ui);cursor:pointer" {
            (children)
        }
    }
}

pub fn render(
    project: &Project,
    categories: &[Category],
    accounts: &[Account],
    members: &[Member],
    txs: &[Tx],
) -> Markup {
    let cat_by_key: HashMap<&str, &Category> =
        categories.iter().map(|c| (c.key.as_str(), c)).collect();
    let acc_by_id: HashMap<Uuid, &Account> = accounts.iter().map(|a| (a.id, a)).collect();
    let mem_by_id: HashMap<Uuid, &Member> = members.iter().map(|m| (m.id, m)).collect();

    let cols = "1.8fr 1fr 1fr 0.8fr 1fr";

    html! {
        div class="screen-enter" {
            (section_head(
                &format!("{} · 142 movimientos", project.name),
                "Transacciones",
                html! {
                    div style="display:flex;gap:10px" {
                        button class="btn btn-ghost" { "⬇ Exportar CSV" }
                        button class="btn btn-white" hx-get="/modals/quick-add" hx-target="#modal-root" hx-swap="innerHTML" { "+ Nueva" }
                    }
                },
            ))

            // filters
            div style="display:flex;gap:10px;margin-bottom:16px;flex-wrap:wrap" {
                div style="position:relative;flex:1;min-width:200px" {
                    span style="position:absolute;left:12px;top:50%;transform:translateY(-50%);color:var(--tx-3);font-size:13px" { "🔍" }
                    input placeholder="Buscar descripción…" style="width:100%;background:var(--surface-0);color:var(--tx-0);border:1px solid var(--line);border-radius:9px;padding:9px 12px 9px 34px;font-size:13px;font-family:var(--font-ui);outline:none";
                }
                (select_control(html! {
                    option { "Todas" }
                    @for c in categories { option { (c.name) } }
                }))
                (select_control(html! {
                    option { "Todos" }
                    @for m in members { option { (m.name) } }
                }))
            }

            // table
            div class="card" style="overflow:hidden" {
                div style=(format!("display:grid;grid-template-columns:{cols};gap:12px;padding:12px 18px;border-bottom:1px solid var(--line);font-size:10.5px;letter-spacing:0.12em;text-transform:uppercase;color:var(--tx-2);font-weight:600")) {
                    span { "Concepto" }
                    span { "Cuenta" }
                    span { "Persona" }
                    span { "Fecha" }
                    span style="text-align:right" { "Monto" }
                }
                @for (i, t) in txs.iter().enumerate() {
                    @let cat = cat_by_key.get(t.cat.as_str());
                    @let acc = acc_by_id.get(&t.account_id);
                    @let mem = mem_by_id.get(&t.who);
                    @let border = if i == txs.len() - 1 { "none" } else { "1px solid var(--line)" };
                    div style=(format!("display:grid;grid-template-columns:{cols};gap:12px;padding:13px 18px;align-items:center;border-bottom:{border}")) {
                        div style="display:flex;align-items:center;gap:11px;min-width:0" {
                            @if let Some(c) = cat { (cat_dot(c, 32.0)) }
                            div style="min-width:0" {
                                div style="font-size:13.5px;font-weight:500;white-space:nowrap;overflow:hidden;text-overflow:ellipsis" { (t.descr) }
                                div style="display:flex;gap:6px;margin-top:3px;align-items:center" {
                                    span style="font-size:11px;color:var(--tx-2)" { (cat.map(|c| c.name.as_str()).unwrap_or(&t.cat)) }
                                    @if let Some(f) = &t.flag { (flag_badge(f)) }
                                }
                            }
                        }
                        div style="font-size:12.5px;color:var(--tx-1)" { @if let Some(a) = acc { (a.icon) " " (a.name) } }
                        div style="display:flex;align-items:center;gap:7px" {
                            @if let Some(m) = mem { (avatar(m, 22.0)) span style="font-size:12.5px;color:var(--tx-1)" { (m.name) } }
                        }
                        div class="num" style="font-size:12px;color:var(--tx-2)" { (t.occurred_label) }
                        div style="text-align:right" { (money_span(t.amount)) }
                    }
                }
            }
        }
    }
}
