//! Accounts & categories management screens (Fase 2 CRUD).

use maud::{html, Markup};

use crate::domain::models::{Account, Category};
use crate::domain::money::fmt;
use crate::views::components::cat_dot;

const INPUT: &str = "background:var(--surface-0);color:var(--tx-0);border:1px solid var(--line);border-radius:9px;padding:10px 12px;font-size:14px;font-family:var(--font-ui);outline:none;width:100%";

pub const ACCOUNT_KINDS: &[(&str, &str, &str)] = &[
    ("cash", "Efectivo", "👛"),
    ("card", "Tarjeta", "💳"),
    ("bank", "Banco", "🏦"),
    ("savings", "Ahorro", "🐷"),
];
pub const CAT_COLORS: &[(&str, &str)] = &[
    ("Azul", "var(--c-blue)"),
    ("Ámbar", "var(--c-amber)"),
    ("Violeta", "var(--c-violet)"),
    ("Teal", "var(--c-teal)"),
    ("Rosa", "var(--c-pink)"),
    ("Rojo", "var(--c-red)"),
    ("Lima", "var(--c-lime)"),
];

fn kind_label(kind: &str) -> &'static str {
    ACCOUNT_KINDS
        .iter()
        .find(|(k, _, _)| *k == kind)
        .map(|(_, l, _)| *l)
        .unwrap_or("Cuenta")
}

fn tabs(active: &str) -> Markup {
    html! {
        div class="seg" style="margin-bottom:18px" {
            a href="/accounts" class="seg-btn" data-selected[active == "accounts"] { "Cuentas" }
            a href="/categories" class="seg-btn" data-selected[active == "categories"] { "Categorías" }
        }
    }
}

fn head(title: &str, active: &str) -> Markup {
    html! {
        div style="margin-bottom:18px" {
            div class="eyebrow" style="margin-bottom:8px" { "Gestión" }
            div style="font-size:22px;font-weight:600;letter-spacing:-0.02em" { (title) }
        }
        (tabs(active))
    }
}

fn error_banner(error: Option<&str>) -> Markup {
    html! {
        @if let Some(e) = error {
            div style="background:color-mix(in oklab, var(--neg) 12%, var(--surface-0));border:1px solid color-mix(in oklab, var(--neg) 32%, var(--line));color:var(--neg);padding:10px 12px;border-radius:9px;font-size:12.5px;margin-bottom:16px" { (e) }
        }
    }
}

pub fn accounts_page(
    csrf: &str,
    accounts: &[Account],
    can_edit: bool,
    error: Option<&str>,
) -> Markup {
    html! {
        div class="screen-enter" {
            (head("Cuentas", "accounts"))
            (error_banner(error))
            @if can_edit {
                form method="post" action="/accounts" class="card" style="padding:var(--pad-card);margin-bottom:var(--gap);display:grid;grid-template-columns:2fr 1fr 1fr 1fr auto;gap:12px;align-items:end" {
                    input type="hidden" name="csrf" value=(csrf);
                    div style="display:flex;flex-direction:column;gap:6px" {
                        span class="eyebrow" { "Nombre" }
                        input name="name" required placeholder="ej. Nu, Bancolombia…" style=(INPUT);
                    }
                    div style="display:flex;flex-direction:column;gap:6px" {
                        span class="eyebrow" { "Tipo" }
                        select name="kind" style=(format!("{INPUT};cursor:pointer")) {
                            @for (k, l, _) in ACCOUNT_KINDS { option value=(k) { (l) } }
                        }
                    }
                    div style="display:flex;flex-direction:column;gap:6px" {
                        span class="eyebrow" { "Icono" }
                        select name="icon" style=(format!("{INPUT};cursor:pointer")) {
                            @for (_, _, ic) in ACCOUNT_KINDS { option value=(ic) { (ic) } }
                        }
                    }
                    div style="display:flex;flex-direction:column;gap:6px" {
                        span class="eyebrow" { "Saldo inicial" }
                        input name="initial" value="0" inputmode="numeric" style=(format!("{INPUT};font-family:var(--font-num)"));
                    }
                    button type="submit" class="btn btn-white" style="height:40px" { "Agregar" }
                }
            }
            div class="card" style="overflow:hidden" {
                @if accounts.is_empty() {
                    div style="padding:40px;text-align:center;color:var(--tx-2);font-size:13px" { "Aún no hay cuentas." }
                }
                @for (i, a) in accounts.iter().enumerate() {
                    @let border = if i == accounts.len() - 1 { "none" } else { "1px solid var(--line)" };
                    div style=(format!("display:flex;align-items:center;gap:14px;padding:14px 18px;border-bottom:{border}")) {
                        div style="width:38px;height:38px;border-radius:10px;background:var(--surface-2);border:1px solid var(--line-2);display:grid;place-items:center;font-size:19px" { (a.icon) }
                        div style="flex:1;min-width:0" {
                            div style="font-size:14px;font-weight:600" { (a.name) }
                            div style="font-size:11.5px;color:var(--tx-2);margin-top:2px" { (kind_label(&a.kind)) }
                        }
                        span class="num" style="font-size:14px;font-weight:600" { (fmt(a.balance)) }
                        @if can_edit {
                            form method="post" action=(format!("/accounts/{}/delete", a.id)) style="margin:0" {
                                input type="hidden" name="csrf" value=(csrf);
                                button type="submit" class="btn btn-ghost" style="font-size:12px;padding:6px 10px" title="Eliminar (solo si no tiene movimientos)" { "🗑" }
                            }
                        }
                    }
                }
            }
        }
    }
}

pub fn categories_page(
    csrf: &str,
    categories: &[Category],
    can_edit: bool,
    error: Option<&str>,
) -> Markup {
    html! {
        div class="screen-enter" {
            (head("Categorías", "categories"))
            (error_banner(error))
            @if can_edit {
                form method="post" action="/categories" class="card" style="padding:var(--pad-card);margin-bottom:var(--gap);display:grid;grid-template-columns:2fr 1fr 1fr 1fr auto;gap:12px;align-items:end" {
                    input type="hidden" name="csrf" value=(csrf);
                    div style="display:flex;flex-direction:column;gap:6px" {
                        span class="eyebrow" { "Nombre" }
                        input name="name" required placeholder="ej. Mascotas" style=(INPUT);
                    }
                    div style="display:flex;flex-direction:column;gap:6px" {
                        span class="eyebrow" { "Tipo" }
                        select name="kind" style=(format!("{INPUT};cursor:pointer")) {
                            option value="expense" { "Gasto" }
                            option value="income" { "Ingreso" }
                        }
                    }
                    div style="display:flex;flex-direction:column;gap:6px" {
                        span class="eyebrow" { "Icono" }
                        input name="icon" value="🏷" maxlength="4" style=(format!("{INPUT};text-align:center"));
                    }
                    div style="display:flex;flex-direction:column;gap:6px" {
                        span class="eyebrow" { "Color" }
                        select name="color" style=(format!("{INPUT};cursor:pointer")) {
                            @for (l, v) in CAT_COLORS { option value=(v) { (l) } }
                        }
                    }
                    button type="submit" class="btn btn-white" style="height:40px" { "Agregar" }
                }
            }
            div class="card" style="overflow:hidden" {
                @for (i, c) in categories.iter().enumerate() {
                    @let border = if i == categories.len() - 1 { "none" } else { "1px solid var(--line)" };
                    div style=(format!("display:flex;align-items:center;gap:14px;padding:14px 18px;border-bottom:{border}")) {
                        (cat_dot(c, 38.0))
                        div style="flex:1;min-width:0" {
                            div style="font-size:14px;font-weight:600" { (c.name) }
                            div style="font-size:11.5px;color:var(--tx-2);margin-top:2px" { @if c.kind == "income" { "Ingreso" } @else { "Gasto" } }
                        }
                        @if can_edit {
                            form method="post" action=(format!("/categories/{}/delete", c.key)) style="margin:0" {
                                input type="hidden" name="csrf" value=(csrf);
                                button type="submit" class="btn btn-ghost" style="font-size:12px;padding:6px 10px" title="Eliminar (solo si no tiene movimientos)" { "🗑" }
                            }
                        }
                    }
                }
            }
        }
    }
}
