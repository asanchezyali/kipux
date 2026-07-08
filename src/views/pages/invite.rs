//! Invite acceptance page (shown when opening an invite link).

use maud::{html, Markup};

fn role_label(role: &str) -> &'static str {
    match role {
        "editor" => "Editor",
        "viewer" => "Lector",
        _ => "Colaborador",
    }
}

fn card(inner: Markup) -> Markup {
    html! {
        div class="card" style="width:420px;max-width:100%;padding:32px;background:var(--surface-1);text-align:center" {
            div style="display:flex;align-items:center;gap:9px;justify-content:center;margin-bottom:22px" {
                div style="width:30px;height:30px;border-radius:9px;background:var(--accent);display:grid;place-items:center;color:var(--accent-ink);font-weight:800;font-size:17px" { "◆" }
                span style="font-weight:700;font-size:17px" { "Finanzas" }
            }
            (inner)
        }
    }
}

pub fn accept_page(project_name: &str, role: &str, token: &str, csrf: &str) -> Markup {
    card(html! {
        div style="font-size:20px;font-weight:600;letter-spacing:-0.02em" { "Te invitaron a colaborar" }
        div style="color:var(--tx-1);font-size:14px;margin-top:10px;line-height:1.5" {
            "Únete a " b { (project_name) } " como " b style="color:var(--accent)" { (role_label(role)) } "."
        }
        form method="post" action=(format!("/invite/{token}/accept")) style="margin-top:24px;display:flex;flex-direction:column;gap:10px" {
            input type="hidden" name="csrf" value=(csrf);
            button type="submit" class="btn btn-white" style="width:100%;padding:12px" { "Unirme al proyecto" }
            a href="/" class="btn btn-ghost" style="width:100%;padding:12px" { "Ahora no" }
        }
    })
}

pub fn invalid_page() -> Markup {
    card(html! {
        div style="font-size:20px;font-weight:600" { "Invitación no válida" }
        div style="color:var(--tx-1);font-size:14px;margin-top:10px;line-height:1.5" {
            "Este enlace expiró o ya fue usado. Pide uno nuevo a quien te invitó."
        }
        a href="/" class="btn btn-white" style="width:100%;padding:12px;margin-top:22px" { "Ir al inicio" }
    })
}
