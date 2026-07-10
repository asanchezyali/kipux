//! Recibos por foto (SDD §14 Fase 6). Upload a receipt photo → Claude vision
//! parses editable line items → confirm creates one expense transaction per
//! item. The item sum is validated live against the parsed total.

use maud::{html, Markup};

use crate::domain::models::{Account, Category, Receipt, ReceiptItem};
use crate::domain::money::fmt;
use crate::views::components::section_head;

const INPUT: &str = "background:var(--surface-0);color:var(--tx-0);border:1px solid var(--line);border-radius:9px;padding:9px 12px;font-size:13px;font-family:var(--font-ui);outline:none;width:100%";

/// Full page: header + upload dropzone + the (initially empty) review panel.
pub fn page(project_name: &str, configured: bool, csrf: &str) -> Markup {
    html! {
        div class="screen-enter" {
            (section_head(
                &format!("{project_name} · escanea un recibo"),
                "Recibos",
                html! {
                    a href="/transactions" class="btn btn-ghost" { "Ver transacciones →" }
                },
            ))

            @if !configured {
                div class="card" style="padding:16px 18px;margin-bottom:16px;border:1px solid color-mix(in oklab, var(--warn) 32%, var(--line));color:var(--warn);font-size:13px" {
                    "El escaneo de recibos no está configurado. Define "
                    span class="num" { "ANTHROPIC_API_KEY" }
                    " en el archivo .env para activarlo."
                }
            }

            div class="card" style="padding:22px" {
                form hx-post="/receipts" hx-encoding="multipart/form-data"
                    hx-target="#receipt-panel" hx-swap="innerHTML"
                    hx-disabled-elt="find button" {
                    input type="hidden" name="csrf" value=(csrf);
                    div style="display:flex;flex-direction:column;gap:14px" {
                        span class="eyebrow" { "Foto del recibo" }
                        input type="file" name="photo" accept="image/*" required
                            disabled[!configured]
                            style=(format!("{INPUT};cursor:pointer;padding:14px 12px"));
                        div style="display:flex;align-items:center;gap:12px" {
                            button type="submit" class="btn btn-white" disabled[!configured] { "📸 Escanear recibo" }
                            span class="htmx-indicator" style="font-size:12.5px;color:var(--tx-2)" { "Leyendo el recibo con IA…" }
                        }
                    }
                }
            }

            div id="receipt-panel" style="margin-top:16px" {}
        }
    }
}

/// Review fragment: editable items + a live sum validated against the parsed
/// total. Posted to `/receipts/{id}/confirm`.
pub fn review(
    csrf: &str,
    receipt: &Receipt,
    items: &[ReceiptItem],
    categories: &[Category],
    accounts: &[Account],
) -> Markup {
    let expense_cats: Vec<&Category> = categories.iter().filter(|c| c.kind == "expense").collect();
    let total = receipt.total;
    // Category options injected for the JS "add item" row (label = icon + name).
    // `serde_json` does NOT escape '<', so a category named "</script>…" could
    // break out of the inline <script>. Escape '<' to < (valid JSON/JS).
    let cats_json = serde_json::to_string(
        &expense_cats
            .iter()
            .map(|c| serde_json::json!({ "k": c.key, "l": format!("{} {}", c.icon, c.name) }))
            .collect::<Vec<_>>(),
    )
    .unwrap_or_else(|_| "[]".to_string())
    .replace('<', "\\u003c");
    html! {
        div class="card screen-enter" style="overflow:hidden" data-total=(total.trunc()) {
            div style="padding:16px 20px;border-bottom:1px solid var(--line);display:flex;justify-content:space-between;align-items:center;gap:12px" {
                div {
                    div style="font-size:15px;font-weight:600" {
                        (receipt.merchant.as_deref().unwrap_or("Recibo"))
                    }
                    @if let Some(d) = receipt.occurred_label.as_deref().filter(|d| !d.is_empty()) {
                        div style="font-size:11.5px;color:var(--tx-2);margin-top:2px" { (d) }
                    }
                }
                div style="text-align:right" {
                    div class="eyebrow" { "Total del recibo" }
                    div class="num" style="font-size:15px;font-weight:600;margin-top:2px" { (fmt(total)) }
                }
            }

            form hx-post=(format!("/receipts/{}/confirm", receipt.id))
                hx-target="#receipt-panel" hx-swap="innerHTML" {
                input type="hidden" name="csrf" value=(csrf);

                div style="padding:18px 20px;display:flex;flex-direction:column;gap:14px" {
                    // account for the whole receipt (category is per item)
                    div style="display:flex;flex-direction:column;gap:7px;max-width:280px" {
                        span class="eyebrow" { "Cuenta" }
                        select name="account_id" style=(format!("{INPUT};cursor:pointer")) {
                            @for a in accounts { option value=(a.id.to_string()) { (a.icon) " " (a.name) } }
                        }
                    }

                    // column headers for the item grid
                    div style="display:grid;grid-template-columns:1fr 150px 150px 32px;gap:10px;padding:0 2px" {
                        span class="eyebrow" { "Concepto" }
                        span class="eyebrow" { "Categoría" }
                        span class="eyebrow" style="text-align:right" { "Monto" }
                        span {}
                    }

                    // editable line items — each with its own category
                    div id="ri-rows" style="display:flex;flex-direction:column;gap:8px" {
                        @if items.is_empty() {
                            div style="font-size:12.5px;color:var(--tx-2)" { "No se detectaron ítems — agrega al menos uno." }
                        }
                        @for (i, it) in items.iter().enumerate() {
                            (item_row(i, &it.description, it.amount, &expense_cats, &guess_cat(&it.description, &expense_cats)))
                        }
                    }

                    div style="display:flex;justify-content:space-between;align-items:center;gap:12px" {
                        button type="button" class="btn btn-ghost" style="font-size:12.5px"
                            onclick="window.__riAdd && window.__riAdd()" { "＋ Agregar ítem" }
                        div style="display:flex;align-items:center;gap:10px" {
                            span class="eyebrow" { "Suma de ítems" }
                            span id="ri-sum" class="num" style="font-size:14px;font-weight:600" {}
                            span id="ri-badge" style="font-size:11px;font-weight:600;padding:3px 8px;border-radius:999px" {}
                        }
                    }
                }

                div style="padding:14px 20px;border-top:1px solid var(--line);display:flex;gap:10px;justify-content:flex-end" {
                    button type="button" class="btn btn-ghost"
                        onclick="document.getElementById('receipt-panel').innerHTML=''" { "Descartar" }
                    button type="submit" class="btn btn-accent" { "Confirmar y registrar" }
                }
            }
        }
        script { "window.__riCats=" (maud::PreEscaped(cats_json)) ";" }
        (sum_script())
    }
}

/// One editable item row: concept · category · amount · remove. `i` is a
/// per-render index used to pair `desc_*` / `cat_*` / `amount_*` on submit.
fn item_row(
    i: usize,
    desc: &str,
    amount: rust_decimal::Decimal,
    cats: &[&Category],
    selected: &str,
) -> Markup {
    html! {
        div class="ri-row" style="display:grid;grid-template-columns:1fr 150px 150px 32px;gap:10px;align-items:center" {
            input name=(format!("desc_{i}")) value=(desc) placeholder="Concepto" style=(INPUT);
            select name=(format!("cat_{i}")) style=(format!("{INPUT};cursor:pointer")) {
                @for c in cats { option value=(c.key) selected[c.key == selected] { (c.icon) " " (c.name) } }
            }
            div style="display:flex;align-items:center;gap:6px;background:var(--surface-0);border:1px solid var(--line);border-radius:9px;padding:0 10px" {
                span class="num" style="color:var(--tx-3);font-size:13px" { "$" }
                input class="ri-amount num" name=(format!("amount_{i}")) value=(amount.trunc().to_string())
                    inputmode="numeric" oninput="window.__riSum && window.__riSum()"
                    style="border:none;background:transparent;font-size:13px;font-weight:600;padding:9px 0;color:var(--tx-0);outline:none;width:100%;font-family:var(--font-num)";
            }
            button type="button" class="btn btn-icon btn-ghost" title="Quitar"
                onclick="this.closest('.ri-row').remove(); window.__riSum && window.__riSum()" { "✕" }
        }
    }
}

/// Pre-select a plausible category for a line item from its description. Matches
/// common Spanish keywords to a category key, but only returns keys that exist
/// in this project (falls back to the first expense category).
fn guess_cat(desc: &str, cats: &[&Category]) -> String {
    let d = desc.to_lowercase();
    const RULES: &[(&str, &[&str])] = &[
        (
            "mercado",
            &[
                "leche", "pan", "huevo", "fruta", "verdura", "arroz", "café", "cafe", "manzana",
                "yogur", "queso", "carne", "pollo", "snack", "mercado", "aceite", "azúcar",
            ],
        ),
        (
            "restaurant",
            &[
                "almuerzo",
                "cena",
                "restaurante",
                "comida",
                "pizza",
                "hamburguesa",
                "menú",
                "menu",
            ],
        ),
        (
            "transporte",
            &[
                "taxi",
                "uber",
                "gasolina",
                "combustible",
                "bus",
                "peaje",
                "parqueadero",
                "pasaje",
            ],
        ),
        (
            "salud",
            &[
                "farmacia",
                "medicamento",
                "droga",
                "medicina",
                "eps",
                "consulta",
            ],
        ),
        (
            "servicios",
            &[
                "luz", "agua", "internet", "celular", "factura", "energía", "gas",
            ],
        ),
        (
            "ocio",
            &["cine", "netflix", "juego", "bar", "cerveza", "concierto"],
        ),
    ];
    let has = |key: &str| cats.iter().any(|c| c.key == key);
    for (key, words) in RULES {
        if has(key) && words.iter().any(|w| d.contains(w)) {
            return (*key).to_string();
        }
    }
    cats.first().map(|c| c.key.clone()).unwrap_or_default()
}

/// Success fragment shown after confirm.
pub fn confirmed(count: usize, total: rust_decimal::Decimal) -> Markup {
    html! {
        div class="card screen-enter" style="padding:22px;text-align:center" {
            div style="font-size:26px;margin-bottom:8px" { "✅" }
            div style="font-size:15px;font-weight:600" {
                (count) " " (if count == 1 { "transacción creada" } else { "transacciones creadas" })
            }
            div class="num" style="font-size:13px;color:var(--tx-2);margin-top:4px" { (fmt(total)) " en total" }
            div style="margin-top:16px;display:flex;gap:10px;justify-content:center" {
                a href="/transactions" class="btn btn-white" { "Ver transacciones" }
                button type="button" class="btn btn-ghost"
                    onclick="document.getElementById('receipt-panel').innerHTML=''" { "Escanear otro" }
            }
        }
    }
}

/// Live item-sum validation + add-row helpers. Rebinds on each fragment load
/// (globals are idempotent). Pure vanilla JS — no build step.
fn sum_script() -> Markup {
    html! {
        script { (maud::PreEscaped(SUM_JS)) }
    }
}

const SUM_JS: &str = r#"
(function () {
  var host = document.querySelector('#receipt-panel [data-total]');
  if (!host) return;
  var target = parseInt(host.getAttribute('data-total') || '0', 10) || 0;
  function digits(v){ return parseInt((v || '').replace(/[^0-9]/g, ''), 10) || 0; }
  window.__riSum = function () {
    var sum = 0;
    host.querySelectorAll('.ri-amount').forEach(function (el) { sum += digits(el.value); });
    var out = document.getElementById('ri-sum');
    var badge = document.getElementById('ri-badge');
    if (out) out.textContent = '$' + sum.toLocaleString('es-CO');
    if (badge) {
      var diff = Math.abs(sum - target);
      var ok = target === 0 ? sum > 0 : diff <= Math.max(1, Math.round(target * 0.01));
      badge.textContent = ok ? '✓ Cuadra' : 'No coincide';
      badge.style.background = ok
        ? 'color-mix(in oklab, var(--pos) 18%, var(--surface-0))'
        : 'color-mix(in oklab, var(--warn) 18%, var(--surface-0))';
      badge.style.color = ok ? 'var(--pos)' : 'var(--warn)';
    }
  };
  var n = host.querySelectorAll('.ri-row').length;
  var inputCss = 'background:var(--surface-0);color:var(--tx-0);border:1px solid var(--line);border-radius:9px;padding:9px 12px;font-size:13px;font-family:var(--font-ui);outline:none;width:100%';
  function catOptions() {
    return (window.__riCats || []).map(function (c) {
      var t = document.createElement('div'); t.textContent = c.l; // escape label
      return '<option value="' + c.k + '">' + t.innerHTML + '</option>';
    }).join('');
  }
  window.__riAdd = function () {
    var rows = document.getElementById('ri-rows');
    if (!rows) return;
    var i = n++;
    var row = document.createElement('div');
    row.className = 'ri-row';
    row.style.cssText = 'display:grid;grid-template-columns:1fr 150px 150px 32px;gap:10px;align-items:center';
    row.innerHTML =
      '<input name="desc_' + i + '" placeholder="Concepto" style="' + inputCss + '">' +
      '<select name="cat_' + i + '" style="' + inputCss + ';cursor:pointer">' + catOptions() + '</select>' +
      '<div style="display:flex;align-items:center;gap:6px;background:var(--surface-0);border:1px solid var(--line);border-radius:9px;padding:0 10px"><span class="num" style="color:var(--tx-3);font-size:13px">$</span>' +
      '<input class="ri-amount num" name="amount_' + i + '" value="0" inputmode="numeric" oninput="window.__riSum && window.__riSum()" style="border:none;background:transparent;font-size:13px;font-weight:600;padding:9px 0;color:var(--tx-0);outline:none;width:100%;font-family:var(--font-num)"></div>' +
      '<button type="button" class="btn btn-icon btn-ghost" title="Quitar" onclick="this.closest(\'.ri-row\').remove(); window.__riSum && window.__riSum()">✕</button>';
    rows.appendChild(row);
  };
  window.__riSum();
})();
"#;
