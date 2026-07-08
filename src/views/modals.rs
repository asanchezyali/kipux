//! HTMX-loaded modal fragments (returned without the base layout and swapped
//! into `#modal-root`). Close = remove the `[data-modal]` overlay. Single-select
//! pickers are wired by `assets/app.js` via `data-pick` groups.

use maud::{html, Markup};

use crate::domain::models::{Account, Category};

const INPUT: &str = "background:var(--surface-0);color:var(--tx-0);border:1px solid var(--line);border-radius:9px;padding:10px 12px;font-size:14px;font-family:var(--font-ui);outline:none;width:100%";
const OVERLAY: &str = "position:fixed;inset:0;background:rgba(0,0,0,0.6);backdrop-filter:blur(4px);display:grid;place-items:center;z-index:40;padding:30px";

/// Quick-add transaction modal (prototype `DesktopQuickAdd`) — a real HTMX form.
pub fn quick_add(
    csrf: &str,
    error: Option<&str>,
    categories: &[Category],
    accounts: &[Account],
) -> Markup {
    let first_cat = categories
        .iter()
        .find(|c| c.key != "ingreso")
        .map(|c| c.key.as_str())
        .unwrap_or("");
    html! {
        div data-modal="1" onclick="this.remove()" style=(OVERLAY) {
            div onclick="event.stopPropagation()" class="card screen-enter" style="width:460px;background:var(--surface-1);overflow:hidden" {
                // header
                div style="padding:18px 22px;border-bottom:1px solid var(--line);display:flex;justify-content:space-between;align-items:center" {
                    span style="font-size:16px;font-weight:600" { "Nueva transacción" }
                    div style="display:flex;gap:8px;align-items:center" {
                        button type="button" class="btn btn-ghost" style="font-size:12px;padding:7px 11px" { "🎙 Voz" }
                        button type="button" class="btn btn-ghost" style="font-size:12px;padding:7px 11px" { "📸 Recibo" }
                        button type="button" onclick="this.closest('[data-modal]').remove()" class="btn btn-icon btn-ghost" { "✕" }
                    }
                }
                form hx-post="/transactions" hx-target="#modal-root" hx-swap="innerHTML" {
                    input type="hidden" name="csrf" value=(csrf);
                    input type="hidden" name="cat" id="qa-cat-input" value=(first_cat);
                    input type="hidden" name="kind" id="qa-kind-input" value="expense";
                    // body
                    div style="padding:22px;display:flex;flex-direction:column;gap:16px" {
                        @if let Some(e) = error {
                            div style="background:color-mix(in oklab, var(--neg) 12%, var(--surface-0));border:1px solid color-mix(in oklab, var(--neg) 32%, var(--line));color:var(--neg);padding:9px 12px;border-radius:9px;font-size:12.5px" { (e) }
                        }
                        div class="seg" style="align-self:flex-start" {
                            button type="button" class="seg-btn" data-pick="qa-kind" data-val="expense" data-selected { "Gasto" }
                            button type="button" class="seg-btn" data-pick="qa-kind" data-val="income" { "Ingreso" }
                            button type="button" class="seg-btn" data-pick="qa-kind" data-val="transfer" { "Transferencia" }
                        }
                        div style="display:flex;flex-direction:column;gap:7px" {
                            span class="eyebrow" { "Monto" }
                            div style="display:flex;align-items:center;gap:8px;background:var(--surface-0);border:1px solid var(--line);border-radius:9px;padding:4px 14px" {
                                span class="num" style="color:var(--tx-3);font-size:22px" { "$" }
                                input class="num" name="amount" value="184.300" inputmode="numeric" style="border:none;background:transparent;font-size:24px;font-weight:600;padding:8px 0;color:var(--tx-0);outline:none;flex:1;width:100%;font-family:var(--font-num)";
                                span class="chip" { "COP" }
                            }
                        }
                        div style="display:flex;flex-direction:column;gap:7px" {
                            span class="eyebrow" { "Concepto" }
                            input name="concept" value="Éxito — mercado semanal" style=(INPUT);
                        }
                        // Gasto / Ingreso fields
                        div id="qa-normal" style="display:grid;grid-template-columns:1fr 1fr;gap:14px" {
                            div style="display:flex;flex-direction:column;gap:7px" {
                                span class="eyebrow" { "Categoría" }
                                div style="display:flex;gap:6px;flex-wrap:wrap" {
                                    @for (i, c) in categories.iter().filter(|c| c.key != "ingreso").take(6).enumerate() {
                                        button type="button" title=(c.name) class="pick-cat" data-pick="qa-cat"
                                            data-val=(c.key) data-selected[i == 0]
                                            style=(format!("--cc:{}", c.color)) { (c.icon) }
                                    }
                                }
                            }
                            div style="display:flex;flex-direction:column;gap:7px" {
                                span class="eyebrow" { "Cuenta" }
                                select name="account_id" style=(format!("{INPUT};cursor:pointer")) {
                                    @for a in accounts { option value=(a.id.to_string()) { (a.name) } }
                                }
                            }
                        }
                        // Transferencia fields (hidden until selected)
                        div id="qa-transfer" style="display:none;grid-template-columns:1fr 1fr;gap:14px" {
                            div style="display:flex;flex-direction:column;gap:7px" {
                                span class="eyebrow" { "Desde" }
                                select name="from_account_id" style=(format!("{INPUT};cursor:pointer")) {
                                    @for a in accounts { option value=(a.id.to_string()) { (a.icon) " " (a.name) } }
                                }
                            }
                            div style="display:flex;flex-direction:column;gap:7px" {
                                span class="eyebrow" { "Hacia" }
                                select name="to_account_id" style=(format!("{INPUT};cursor:pointer")) {
                                    @for a in accounts.iter().rev() { option value=(a.id.to_string()) { (a.icon) " " (a.name) } }
                                }
                            }
                        }
                    }
                    // footer
                    div style="padding:16px 22px;border-top:1px solid var(--line);display:flex;gap:10px;justify-content:flex-end" {
                        button type="button" onclick="this.closest('[data-modal]').remove()" class="btn btn-ghost" { "Cancelar" }
                        button type="submit" class="btn btn-white" { "Guardar transacción" }
                    }
                }
            }
        }
    }
}

/// Invite modal — pick a role and generate a shareable link.
pub fn invite(csrf: &str, role: &str, link: Option<&str>) -> Markup {
    html! {
        div data-modal="1" onclick="this.remove()" style=(OVERLAY) {
            div onclick="event.stopPropagation()" class="card screen-enter" style="width:460px;background:var(--surface-1);overflow:hidden" {
                div style="padding:18px 22px;border-bottom:1px solid var(--line);display:flex;justify-content:space-between;align-items:center" {
                    span style="font-size:16px;font-weight:600" { "Invitar colaborador" }
                    button type="button" onclick="this.closest('[data-modal]').remove()" class="btn btn-icon btn-ghost" { "✕" }
                }
                form hx-post="/invites" hx-target="#modal-root" hx-swap="innerHTML" {
                    input type="hidden" name="csrf" value=(csrf);
                    div style="padding:22px;display:flex;flex-direction:column;gap:16px" {
                        div style="font-size:13px;color:var(--tx-1);line-height:1.5" {
                            "Genera un enlace de invitación para este proyecto. Quien lo abra e inicie sesión entrará con el rol elegido."
                        }
                        div style="display:flex;flex-direction:column;gap:7px" {
                            span class="eyebrow" { "Rol" }
                            select name="role" style=(format!("{INPUT};cursor:pointer")) {
                                option value="editor" selected[role == "editor"] { "Editor — puede registrar" }
                                option value="viewer" selected[role == "viewer"] { "Lector — solo ver" }
                            }
                        }
                        @if let Some(l) = link {
                            div style="display:flex;flex-direction:column;gap:7px" {
                                span class="eyebrow" { "Enlace de invitación" }
                                input readonly value=(l) onclick="this.select()"
                                    style=(format!("{INPUT};font-family:var(--font-num);font-size:12.5px"));
                                div style="font-size:11.5px;color:var(--tx-2)" { "Cópialo y compártelo. Caduca en 7 días." }
                            }
                        }
                    }
                    div style="padding:16px 22px;border-top:1px solid var(--line);display:flex;gap:10px;justify-content:flex-end" {
                        button type="button" onclick="this.closest('[data-modal]').remove()" class="btn btn-ghost" { "Cerrar" }
                        button type="submit" class="btn btn-white" { @if link.is_some() { "Regenerar" } @else { "Generar enlace" } }
                    }
                }
            }
        }
    }
}

const PROJ_ICONS: &[&str] = &["🏠", "✈️", "👤", "🚗", "💍", "🏢", "🎓", "🐶"];
const PROJ_COLORS: &[&str] = &[
    "var(--c-violet)",
    "var(--c-blue)",
    "var(--c-teal)",
    "var(--c-amber)",
    "var(--c-pink)",
    "var(--accent)",
];
const TEMPLATES: &[(&str, &str)] = &[
    ("En blanco", "Empieza de cero"),
    ("Hogar", "Categorías del día a día"),
    ("Viaje", "Gastos compartidos + splits"),
];
const CURRENCIES: &[(&str, &str)] = &[
    ("COP", "Peso colombiano"),
    ("USD", "Dólar"),
    ("EUR", "Euro"),
    ("MXN", "Peso mexicano"),
];

/// New-project modal (prototype `NewProjectModal`) — a real HTMX form.
pub fn new_project(csrf: &str, error: Option<&str>, name: &str) -> Markup {
    html! {
        div data-modal="1" onclick="this.remove()" style=(OVERLAY) {
            div onclick="event.stopPropagation()" class="card screen-enter" style="width:500px;background:var(--surface-1);overflow:hidden" {
                div style="padding:18px 22px;border-bottom:1px solid var(--line);display:flex;justify-content:space-between;align-items:center" {
                    div {
                        div class="eyebrow" style="margin-bottom:6px" { "Nuevo" }
                        span style="font-size:17px;font-weight:600" { "Crear proyecto" }
                    }
                    button type="button" onclick="this.closest('[data-modal]').remove()" class="btn btn-icon btn-ghost" { "✕" }
                }

                form hx-post="/projects" hx-target="#modal-root" hx-swap="innerHTML" {
                    input type="hidden" name="csrf" value=(csrf);
                    input type="hidden" name="icon" id="np-icon-input" value="🏠";
                    input type="hidden" name="color" id="np-color-input" value="var(--c-violet)";
                    div class="scroll" style="padding:22px;display:flex;flex-direction:column;gap:18px;max-height:560px;overflow-y:auto" {
                        @if let Some(e) = error {
                            div style="background:color-mix(in oklab, var(--neg) 12%, var(--surface-0));border:1px solid color-mix(in oklab, var(--neg) 32%, var(--line));color:var(--neg);padding:9px 12px;border-radius:9px;font-size:12.5px" { (e) }
                        }
                        // icon preview + name
                        div style="display:flex;gap:14px;align-items:center" {
                            div id="np-preview" style="width:54px;height:54px;border-radius:14px;flex:none;display:grid;place-items:center;font-size:26px;background:color-mix(in oklab, var(--c-violet) 22%, var(--surface-2));border:1px solid color-mix(in oklab, var(--c-violet) 36%, transparent)" { "🏠" }
                            div style="flex:1" {
                                span class="eyebrow" style="display:block;margin-bottom:7px" { "Nombre" }
                                input name="name" value=(name) placeholder="ej. Apartamento, Boda, Negocio…" required autofocus style=(INPUT);
                            }
                        }
                        // icon picker
                        div {
                            span class="eyebrow" style="display:block;margin-bottom:9px" { "Icono" }
                            div style="display:flex;gap:8px;flex-wrap:wrap" {
                                @for (i, ic) in PROJ_ICONS.iter().enumerate() {
                                    button type="button" class="pick-icon" data-pick="np-icon" data-val=(ic) data-selected[i == 0] { (ic) }
                                }
                            }
                        }
                        // color picker
                        div {
                            span class="eyebrow" style="display:block;margin-bottom:9px" { "Color" }
                            div style="display:flex;gap:10px" {
                                @for (i, c) in PROJ_COLORS.iter().enumerate() {
                                    button type="button" class="pick-color" data-pick="np-color" data-val=(c) data-selected[i == 0] style=(format!("background:{c}")) {}
                                }
                            }
                        }
                        // currency + template
                        div style="display:grid;grid-template-columns:1fr 1fr;gap:14px" {
                            div {
                                span class="eyebrow" style="display:block;margin-bottom:7px" { "Moneda base" }
                                select name="currency" style=(format!("{INPUT};cursor:pointer")) {
                                    @for (code, cname) in CURRENCIES { option value=(code) { (code) " · " (cname) } }
                                }
                            }
                            div {
                                span class="eyebrow" style="display:block;margin-bottom:7px" { "Plantilla" }
                                select name="template" style=(format!("{INPUT};cursor:pointer")) {
                                    @for (t, d) in TEMPLATES { option { (t) " — " (d) } }
                                }
                            }
                        }
                        div style="font-size:11.5px;color:var(--tx-2)" { "Se crean categorías y una cuenta de efectivo por defecto. Podrás invitar colaboradores luego." }
                    }

                    div style="padding:16px 22px;border-top:1px solid var(--line);display:flex;gap:10px;justify-content:flex-end;align-items:center" {
                        button type="button" onclick="this.closest('[data-modal]').remove()" class="btn btn-ghost" { "Cancelar" }
                        button type="submit" class="btn btn-white" { "Crear proyecto" }
                    }
                }
            }
        }
    }
}
