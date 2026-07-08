//! Public auth pages (login / signup), styled with the app design system.

use maud::{html, Markup};

const INPUT: &str = "background:var(--surface-0);color:var(--tx-0);border:1px solid var(--line);border-radius:9px;padding:11px 13px;font-size:14px;font-family:var(--font-ui);outline:none;width:100%";

fn brand() -> Markup {
    html! {
        div style="display:flex;align-items:center;gap:9px;margin-bottom:24px" {
            div style="width:30px;height:30px;border-radius:9px;background:var(--accent);display:grid;place-items:center;color:var(--accent-ink);font-weight:800;font-size:17px" { "◆" }
            span style="font-weight:700;font-size:17px;letter-spacing:-0.01em" { "Finanzas" }
        }
    }
}

fn error_banner(error: Option<&str>) -> Markup {
    html! {
        @if let Some(e) = error {
            div style="background:color-mix(in oklab, var(--neg) 12%, var(--surface-0));border:1px solid color-mix(in oklab, var(--neg) 32%, var(--line));color:var(--neg);padding:10px 12px;border-radius:9px;font-size:12.5px;margin-bottom:16px" { (e) }
        }
    }
}

fn field(label: &str, input: Markup) -> Markup {
    html! {
        div style="display:flex;flex-direction:column;gap:6px" {
            span class="eyebrow" { (label) }
            (input)
        }
    }
}

pub fn login_page(csrf: &str, error: Option<&str>, next: Option<&str>, email: &str) -> Markup {
    html! {
        div class="card" style="width:400px;max-width:100%;padding:32px;background:var(--surface-1)" {
            (brand())
            div style="font-size:20px;font-weight:600;letter-spacing:-0.02em" { "Inicia sesión" }
            div style="color:var(--tx-2);font-size:13px;margin-top:4px;margin-bottom:22px" { "Bienvenida de vuelta a tus finanzas." }
            (error_banner(error))
            form method="post" action="/login" style="display:flex;flex-direction:column;gap:14px" {
                input type="hidden" name="csrf" value=(csrf);
                @if let Some(n) = next { input type="hidden" name="next" value=(n); }
                (field("Correo", html! {
                    input type="email" name="email" value=(email) required autofocus autocomplete="email" style=(INPUT);
                }))
                (field("Contraseña", html! {
                    input type="password" name="password" required autocomplete="current-password" style=(INPUT);
                }))
                button type="submit" class="btn btn-white" style="width:100%;padding:12px;margin-top:4px" { "Entrar" }
            }
            div style="margin-top:18px;font-size:12.5px;color:var(--tx-2);text-align:center" {
                "¿No tienes cuenta? " a href="/signup" style="color:var(--accent);font-weight:600" { "Regístrate" }
            }
            div style="margin-top:16px;padding:10px 12px;border:1px dashed var(--line-2);border-radius:9px;font-size:11.5px;color:var(--tx-3);text-align:center" {
                "Demo · valentina@kipux.app · contraseña: " span class="num" { "finanzas" }
            }
        }
    }
}

pub fn signup_page(csrf: &str, error: Option<&str>, name: &str, email: &str) -> Markup {
    html! {
        div class="card" style="width:400px;max-width:100%;padding:32px;background:var(--surface-1)" {
            (brand())
            div style="font-size:20px;font-weight:600;letter-spacing:-0.02em" { "Crea tu cuenta" }
            div style="color:var(--tx-2);font-size:13px;margin-top:4px;margin-bottom:22px" { "Únete al proyecto compartido y empieza a registrar." }
            (error_banner(error))
            form method="post" action="/signup" style="display:flex;flex-direction:column;gap:14px" {
                input type="hidden" name="csrf" value=(csrf);
                (field("Nombre", html! {
                    input type="text" name="name" value=(name) required autofocus autocomplete="name" style=(INPUT);
                }))
                (field("Correo", html! {
                    input type="email" name="email" value=(email) required autocomplete="email" style=(INPUT);
                }))
                (field("Contraseña", html! {
                    input type="password" name="password" required minlength="6" autocomplete="new-password" style=(INPUT);
                }))
                button type="submit" class="btn btn-white" style="width:100%;padding:12px;margin-top:4px" { "Crear cuenta" }
            }
            div style="margin-top:18px;font-size:12.5px;color:var(--tx-2);text-align:center" {
                "¿Ya tienes cuenta? " a href="/login" style="color:var(--accent);font-weight:600" { "Inicia sesión" }
            }
        }
    }
}
