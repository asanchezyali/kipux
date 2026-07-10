//! App shell: `<head>`, responsive sidebar, content slot. Ported from the
//! prototype's `app.jsx` sidebar — but as a real responsive app (no scaled
//! showcase stage / fake browser window).

use maud::{html, Markup, DOCTYPE};

use crate::domain::models::{Member, Project, ProjectCard};
use crate::domain::money::fmt;
use crate::views::components::avatar;

pub struct Shell<'a> {
    pub project: &'a Project,
    pub members: &'a [Member],
    pub projects: &'a [ProjectCard],
    pub user_name: &'a str,
    pub active: &'a str,
}

const NAV: &[(&str, &str, &str)] = &[
    ("dash", "◧", "Dashboard"),
    ("tx", "≣", "Transacciones"),
    ("budgets", "◔", "Presupuestos"),
    ("investments", "↗", "Inversiones"),
];

const NAV_MUTED: &[(&str, &str, &str)] = &[
    ("👛", "Cuentas", "/accounts"),
    ("🎯", "Metas de ahorro", "#"),
    ("📸", "Recibos", "/receipts"),
    ("↻", "Recurrentes", "#"),
    ("📊", "Reportes", "#"),
];

fn sidebar(s: &Shell) -> Markup {
    let p = s.project;
    html! {
        aside class="sidebar" {
            // brand
            a href="/" style="display:flex;align-items:center;gap:9px;padding:4px 8px 16px;color:var(--tx-0)" {
                div style="width:26px;height:26px;border-radius:8px;background:var(--accent);display:grid;place-items:center;color:var(--accent-ink);font-weight:800;font-size:15px" { "◆" }
                span style="font-weight:700;font-size:15px;letter-spacing:-0.01em" { "Finanzas" }
            }

            // project switcher (toggles a popover; see assets/app.js)
            div style="position:relative;margin-bottom:16px" {
                button type="button" data-switcher-toggle
                    style="width:100%;display:flex;align-items:center;gap:10px;padding:9px 10px;border-radius:var(--r-sm);background:var(--surface-2);border:1px solid var(--line);cursor:pointer;color:var(--tx-0)" {
                    div style=(format!("width:24px;height:24px;border-radius:7px;background:color-mix(in oklab, {} 24%, var(--surface-3));display:grid;place-items:center;font-size:13px", p.color)) { (p.icon) }
                    div style="flex:1;text-align:left;min-width:0" {
                        div style="font-size:13px;font-weight:600;line-height:1" { (p.name) }
                        div style="font-size:10px;color:var(--tx-2);margin-top:3px" { "Proyecto activo · " (p.currency) }
                    }
                    span style="color:var(--tx-2);font-size:11px" { "▾" }
                }
                div class="switcher-pop card" hidden
                    style="position:absolute;top:calc(100% + 6px);left:0;width:256px;z-index:30;padding:8px;background:var(--surface-2);box-shadow:0 20px 60px -20px rgba(0,0,0,0.9)" {
                    div class="eyebrow" style="padding:8px 10px 6px" { "Cambiar de proyecto" }
                    @for pr in s.projects {
                        @let active = pr.id == p.id;
                        @let bg = if active { "var(--surface-3)" } else { "transparent" };
                        a href=(format!("/projects/{}/select", pr.id)) style=(format!("width:100%;display:flex;align-items:center;gap:11px;padding:9px 10px;border-radius:var(--r-sm);background:{bg};color:var(--tx-0);text-align:left")) {
                            div style=(format!("width:30px;height:30px;border-radius:9px;display:grid;place-items:center;font-size:15px;background:color-mix(in oklab, {} 22%, var(--surface-3))", pr.color)) { (pr.icon) }
                            div style="flex:1;min-width:0" {
                                div style="font-size:13px;font-weight:600" { (pr.name) }
                                div class="num" style="font-size:10.5px;color:var(--tx-2);margin-top:2px" { (fmt(pr.balance)) }
                            }
                            @if active { span style="color:var(--accent);font-size:13px" { "✓" } }
                        }
                    }
                    div style="height:1px;background:var(--line);margin:6px 4px" {}
                    button type="button" onclick="this.closest('.switcher-pop').setAttribute('hidden','')"
                        hx-get="/modals/new-project" hx-target="#modal-root" hx-swap="innerHTML"
                        style="width:100%;display:flex;align-items:center;gap:11px;padding:9px 10px;border-radius:var(--r-sm);background:transparent;border:none;cursor:pointer;color:var(--tx-0)" {
                        div style="width:30px;height:30px;border-radius:9px;display:grid;place-items:center;font-size:18px;font-weight:300;border:1px solid var(--line-2)" { "+" }
                        span style="font-size:13px;font-weight:600" { "Crear proyecto" }
                    }
                    a href="/projects" style="width:100%;display:block;padding:9px 10px;border-radius:var(--r-sm);color:var(--tx-2);font-size:12.5px;font-weight:600" { "Ver todos los proyectos →" }
                }
            }

            // primary nav
            div style="display:flex;flex-direction:column;gap:2px" {
                @for (k, icon, label) in NAV {
                    @let active = *k == s.active;
                    @let bg = if active { "var(--surface-3)" } else { "transparent" };
                    @let col = if active { "var(--tx-0)" } else { "var(--tx-1)" };
                    @let icol = if active { "var(--accent)" } else { "var(--tx-2)" };
                    @let weight = if active { "600" } else { "500" };
                    @let href = match *k {
                        "dash" => "/",
                        "tx" => "/transactions",
                        "budgets" => "/budgets",
                        "investments" => "/investments",
                        _ => "#",
                    };
                    a href=(href) style=(format!("display:flex;align-items:center;gap:11px;padding:9px 10px;border-radius:var(--r-sm);background:{bg};color:{col};font-size:13px;font-weight:{weight}")) {
                        span style=(format!("font-size:15px;width:18px;text-align:center;color:{icol}")) { (icon) }
                        (label)
                    }
                }
            }

            div style="height:1px;background:var(--line);margin:14px 8px" {}
            div class="eyebrow" style="padding:0 10px 8px" { "Gestión" }
            div style="display:flex;flex-direction:column;gap:2px" {
                @for (icon, label, href) in NAV_MUTED {
                    @let active = ((*href == "/accounts") && (s.active == "accounts" || s.active == "categories"))
                        || (*href == "/receipts" && s.active == "receipts");
                    @let bg = if active { "var(--surface-3)" } else { "transparent" };
                    @let col = if active { "var(--tx-0)" } else { "var(--tx-2)" };
                    a href=(href) style=(format!("display:flex;align-items:center;gap:11px;padding:8px 10px;border-radius:var(--r-sm);background:{bg};color:{col};font-size:12.5px;font-weight:500")) {
                        span style="font-size:13px;width:18px;text-align:center" { (icon) }
                        (label)
                    }
                }
            }

            div style="flex:1" {}

            // members
            div style="border-top:1px solid var(--line);display:flex;align-items:center;gap:9px;padding:12px 8px 8px" {
                div style="display:flex" {
                    @for (i, m) in s.members.iter().enumerate() {
                        div style=(format!("margin-left:{}px", if i > 0 { -7 } else { 0 })) { (avatar(m, 26.0)) }
                    }
                }
                button hx-get="/modals/invite" hx-target="#modal-root" hx-swap="innerHTML"
                    style="background:none;border:none;cursor:pointer;font-size:11.5px;color:var(--tx-2);font-weight:600;padding:0" { "+ Invitar" }
            }
            // session / logout
            div style="display:flex;align-items:center;justify-content:space-between;gap:8px;padding:0 8px 2px" {
                span style="font-size:11px;color:var(--tx-3);min-width:0;overflow:hidden;text-overflow:ellipsis;white-space:nowrap" { (s.user_name) }
                a href="/logout" style="font-size:11.5px;color:var(--tx-2);font-weight:600;flex:none" { "Cerrar sesión →" }
            }
        }
    }
}

/// Minimal shell for public (unauthenticated) pages — centered, no sidebar.
pub fn base_public(title: &str, content: Markup) -> Markup {
    html! {
        (DOCTYPE)
        html lang="es" {
            head {
                meta charset="UTF-8";
                meta name="viewport" content="width=device-width, initial-scale=1.0";
                title { (title) " · Finanzas" }
                link rel="preconnect" href="https://fonts.googleapis.com";
                link rel="preconnect" href="https://fonts.gstatic.com" crossorigin;
                link rel="stylesheet" href="https://fonts.googleapis.com/css2?family=Geist:wght@400;500;600;700;800&family=Geist+Mono:wght@400;500;600&family=Hanken+Grotesk:wght@400;500;600;700&display=swap";
                link rel="stylesheet" href="/assets/app.css?v=6";
                link rel="manifest" href="/manifest.json";
                meta name="theme-color" content="#08080a";
                link rel="apple-touch-icon" href="/assets/icon-192.png";
                meta name="apple-mobile-web-app-capable" content="yes";
                meta name="apple-mobile-web-app-status-bar-style" content="black-translucent";
                script src="/assets/pwa.js" defer {}
            }
            body style="min-height:100vh;display:grid;place-items:center;padding:24px" {
                (content)
            }
        }
    }
}

pub fn base(title: &str, shell: Shell, content: Markup) -> Markup {
    html! {
        (DOCTYPE)
        html lang="es" {
            head {
                meta charset="UTF-8";
                meta name="viewport" content="width=device-width, initial-scale=1.0";
                title { (title) " · Finanzas" }
                link rel="preconnect" href="https://fonts.googleapis.com";
                link rel="preconnect" href="https://fonts.gstatic.com" crossorigin;
                link rel="stylesheet" href="https://fonts.googleapis.com/css2?family=Geist:wght@400;500;600;700;800&family=Geist+Mono:wght@400;500;600&family=Hanken+Grotesk:wght@400;500;600;700&display=swap";
                link rel="stylesheet" href="/assets/app.css?v=6";
                link rel="manifest" href="/manifest.json";
                meta name="theme-color" content="#08080a";
                link rel="apple-touch-icon" href="/assets/icon-192.png";
                meta name="apple-mobile-web-app-capable" content="yes";
                meta name="apple-mobile-web-app-status-bar-style" content="black-translucent";
                script src="/assets/htmx.min.js" defer {}
                script src="/assets/htmx-ext-sse.js" defer {}
                script src="/assets/alpine.min.js" defer {}
                script src="/assets/app.js?v=6" defer {}
                script src="/assets/pwa.js" defer {}
            }
            body {
                // Live event stream for the active project (SDD §8).
                div class="app" hx-ext="sse" sse-connect="/events" {
                    (sidebar(&shell))
                    main class="content scroll" { (content) }
                    div id="toast-root" sse-swap="budget-alert" hx-swap="innerHTML"
                        style="position:fixed;right:24px;top:24px;z-index:60;display:flex;flex-direction:column;gap:10px" {}
                }
                button class="btn btn-accent" style="position:fixed;right:24px;bottom:24px;z-index:20;box-shadow:0 10px 30px -8px color-mix(in oklab, var(--accent) 55%, transparent)"
                    hx-get="/modals/quick-add" hx-target="#modal-root" hx-swap="innerHTML" { "+ Entrada rápida" }
                div id="modal-root" {}
            }
        }
    }
}
