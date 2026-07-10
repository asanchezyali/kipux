//! Recibos por foto (SDD §14 Fase 6). Upload a photo → Claude vision parses it
//! → review/edit items → confirm creates one expense transaction per item.

use std::collections::HashMap;

use axum::extract::{Multipart, Path, State};
use axum::response::{IntoResponse, Redirect, Response};
use axum::Form;
use maud::Markup;
use rust_decimal::Decimal;
use tower_sessions::Session;
use uuid::Uuid;

use crate::access::{require_member, resolve_project};
use crate::auth::AuthSession;
use crate::db;
use crate::domain::models::{Account, Category, Project};
use crate::error::AppError;
use crate::routes::auth::csrf_token;
use crate::sse::{self, Event};
use crate::state::AppState;
use crate::views::layout::{base, Shell};
use crate::views::pages;

const UPLOAD_DIR: &str = "uploads";
const MAX_IMAGE_BYTES: usize = 10 * 1024 * 1024;

/// GET /receipts — full page with the upload dropzone and empty review panel.
pub async fn page(
    session: Session,
    auth: AuthSession,
    State(state): State<AppState>,
) -> Result<Markup, AppError> {
    let user = auth
        .user
        .ok_or_else(|| anyhow::anyhow!("unauthenticated"))?;
    let pool = &state.pool;
    let project = resolve_project(&session, pool, user.id).await?;
    require_member(pool, project.id, user.id, "viewer").await?;
    let members = db::members(pool, project.id).await?;
    let projects = db::projects_all(pool, user.id).await?;

    let csrf = csrf_token(&session).await;
    let content = pages::receipts::page(&project.name, state.claude.is_configured(), &csrf);
    Ok(base(
        "Recibos",
        Shell {
            project: &project,
            members: &members,
            projects: &projects,
            user_name: &user.name,
            active: "receipts",
        },
        content,
    ))
}

/// A small error fragment swapped into `#receipt-panel`.
fn panel_error(msg: &str) -> Markup {
    maud::html! {
        div class="card" style="padding:16px 18px;border:1px solid color-mix(in oklab, var(--neg) 32%, var(--line));color:var(--neg);font-size:13px" {
            (msg)
        }
    }
}

/// POST /receipts — multipart photo → Claude parse → review fragment.
pub async fn upload(
    session: Session,
    auth: AuthSession,
    State(state): State<AppState>,
    mut multipart: Multipart,
) -> Response {
    let Some(user) = auth.user else {
        return Redirect::to("/login").into_response();
    };
    let pool = &state.pool;
    let project = match resolve_project(&session, pool, user.id).await {
        Ok(p) => p,
        Err(_) => return panel_error("No se pudo resolver el proyecto.").into_response(),
    };
    if require_member(pool, project.id, user.id, "editor")
        .await
        .is_err()
    {
        return panel_error("Necesitas permiso de editor para registrar recibos.").into_response();
    }
    if !state.claude.is_configured() {
        return panel_error("El escaneo de recibos no está configurado (falta ANTHROPIC_API_KEY).")
            .into_response();
    }

    // Pull the csrf token and the photo field (the hidden csrf input precedes
    // the file input in the form, so it streams first).
    let mut bytes: Vec<u8> = Vec::new();
    let mut declared_type: Option<String> = None;
    let mut csrf = String::new();
    loop {
        match multipart.next_field().await {
            Ok(Some(field)) => match field.name() {
                Some("csrf") => csrf = field.text().await.unwrap_or_default(),
                Some("photo") => {
                    declared_type = field.content_type().map(|s| s.to_string());
                    match field.bytes().await {
                        Ok(b) => bytes = b.to_vec(),
                        Err(_) => return panel_error("No se pudo leer la imagen.").into_response(),
                    }
                    break;
                }
                _ => continue,
            },
            Ok(None) => break,
            Err(_) => return panel_error("Formulario inválido.").into_response(),
        }
    }

    // CSRF check (consistent with the other POST handlers; done before spending
    // an Anthropic call). SameSite=Lax already blocks cross-site cookies.
    if csrf != csrf_token(&session).await {
        return panel_error("Tu sesión expiró, recarga la página.").into_response();
    }

    if bytes.is_empty() {
        return panel_error("Selecciona una foto del recibo.").into_response();
    }
    if bytes.len() > MAX_IMAGE_BYTES {
        return panel_error("La imagen es demasiado grande (máx. 10 MB).").into_response();
    }
    let Some(media_type) = detect_media_type(&bytes, declared_type.as_deref()) else {
        return panel_error("Formato no soportado. Usa JPG, PNG, WebP o GIF.").into_response();
    };

    let parsed = match state.claude.parse_receipt(&bytes, media_type).await {
        Ok(p) => p,
        Err(e) => {
            tracing::error!("receipt parse failed: {e:?}");
            return panel_error("No pudimos leer el recibo. Intenta con una foto más nítida.")
                .into_response();
        }
    };

    // Persist the image to disk (best-effort) and the parsed receipt to the DB.
    let receipt_id = Uuid::new_v4();
    let ext = ext_for(media_type);
    let path = format!("{UPLOAD_DIR}/{receipt_id}.{ext}");
    if let Err(e) = tokio::fs::create_dir_all(UPLOAD_DIR).await {
        tracing::error!("mkdir {UPLOAD_DIR}: {e:?}");
    }
    if let Err(e) = tokio::fs::write(&path, &bytes).await {
        tracing::error!("writing {path}: {e:?}");
    }

    let stored_id = match db::create_receipt(pool, project.id, user.id, &path, &parsed).await {
        Ok(id) => id,
        Err(e) => {
            tracing::error!("storing receipt: {e:?}");
            return panel_error("No se pudo guardar el recibo.").into_response();
        }
    };

    let receipt = match db::receipt_by_id(pool, project.id, stored_id).await {
        Ok(Some(r)) => r,
        _ => return panel_error("No se pudo cargar el recibo.").into_response(),
    };
    let items = db::receipt_items(pool, stored_id).await.unwrap_or_default();
    let categories = db::categories(pool, project.id).await.unwrap_or_default();
    let accounts = db::accounts(pool, project.id).await.unwrap_or_default();
    let token = csrf_token(&session).await;

    pages::receipts::review(&token, &receipt, &items, &categories, &accounts).into_response()
}

/// POST /receipts/{id}/confirm — create one expense transaction per edited item.
pub async fn confirm(
    session: Session,
    auth: AuthSession,
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
    Form(form): Form<HashMap<String, String>>,
) -> Response {
    let Some(user) = auth.user else {
        return Redirect::to("/login").into_response();
    };
    let pool = &state.pool;
    let project = match resolve_project(&session, pool, user.id).await {
        Ok(p) => p,
        Err(_) => return panel_error("No se pudo resolver el proyecto.").into_response(),
    };
    if require_member(pool, project.id, user.id, "editor")
        .await
        .is_err()
    {
        return panel_error("Necesitas permiso de editor.").into_response();
    }

    if form.get("csrf").map(String::as_str) != Some(csrf_token(&session).await.as_str()) {
        return panel_error("Tu sesión expiró, intenta de nuevo.").into_response();
    }

    let Some(account_id) = form
        .get("account_id")
        .and_then(|s| Uuid::parse_str(s.trim()).ok())
    else {
        return panel_error("Selecciona una cuenta.").into_response();
    };

    // Valid expense category keys (per-item `cat_*` must be one of these; a bad
    // or missing value falls back to the first, avoiding an FK violation).
    let categories = db::categories(pool, project.id).await.unwrap_or_default();
    let expense_keys: std::collections::HashSet<&str> = categories
        .iter()
        .filter(|c| c.kind == "expense")
        .map(|c| c.key.as_str())
        .collect();
    let Some(fallback_cat) = categories
        .iter()
        .find(|c| c.kind == "expense")
        .map(|c| c.key.clone())
    else {
        return panel_error("El proyecto no tiene categorías de gasto.").into_response();
    };

    // Collect (index, desc, cat, amount) by scanning desc_* / cat_* / amount_*,
    // then sort by the row index so items keep the on-screen order (the form is
    // an unordered map).
    let mut indexed: Vec<(usize, String, String, Decimal)> = Vec::new();
    for (k, v) in &form {
        let Some(suffix) = k.strip_prefix("desc_") else {
            continue;
        };
        let Ok(idx) = suffix.parse::<usize>() else {
            continue;
        };
        let desc = v.trim();
        let amount = form
            .get(&format!("amount_{suffix}"))
            .map(|s| parse_amount(s))
            .unwrap_or(Decimal::ZERO);
        if desc.is_empty() || amount.is_zero() {
            continue;
        }
        let cat = match form.get(&format!("cat_{suffix}")).map(String::as_str) {
            Some(c) if expense_keys.contains(c) => c.to_string(),
            _ => fallback_cat.clone(),
        };
        indexed.push((idx, desc.to_string(), cat, amount));
    }
    indexed.sort_by_key(|(i, ..)| *i);
    let items: Vec<(String, String, Decimal)> =
        indexed.into_iter().map(|(_, d, c, a)| (d, c, a)).collect();

    if items.is_empty() {
        return panel_error("Agrega al menos un ítem con concepto y monto.").into_response();
    }

    // Create all item transactions + mark confirmed atomically (one DB txn) so a
    // partial failure can't leave duplicates on retry.
    let (created, total) =
        match db::confirm_receipt(pool, project.id, id, user.id, account_id, &items).await {
            Ok(db::ConfirmOutcome::Ok { created, total }) => (created, total),
            Ok(db::ConfirmOutcome::AlreadyConfirmed) => {
                return panel_error("Este recibo ya fue confirmado.").into_response()
            }
            Ok(db::ConfirmOutcome::NotFound) => {
                return panel_error("Recibo no encontrado.").into_response()
            }
            Ok(db::ConfirmOutcome::AccountInvalid) => {
                return panel_error("La cuenta no pertenece al proyecto.").into_response()
            }
            Err(e) => {
                tracing::error!("confirming receipt: {e:?}");
                return panel_error("No se pudieron registrar las transacciones.").into_response();
            }
        };

    // Live-update any open Transactions view (SSE tx-added per new row).
    emit_receipt_rows(&state, &project, created).await;

    pages::receipts::confirmed(created, total).into_response()
}

/// Broadcast the freshly-created rows so open sessions update without a refresh.
async fn emit_receipt_rows(state: &AppState, project: &Project, count: usize) {
    if count == 0 {
        return;
    }
    let pool = &state.pool;
    let categories: Vec<Category> = db::categories(pool, project.id).await.unwrap_or_default();
    let accounts: Vec<Account> = db::accounts(pool, project.id).await.unwrap_or_default();
    let members = db::members(pool, project.id).await.unwrap_or_default();
    let Ok(mut rows) = db::recent_transactions(pool, project.id, count as i64).await else {
        return;
    };
    rows.reverse(); // oldest first → afterbegin prepend leaves newest on top
    for t in &rows {
        let row = pages::transactions::row_from(t, &categories, &accounts, &members).into_string();
        sse::publish(
            &state.events,
            Event {
                project_id: project.id,
                name: "tx-added",
                data: row,
            },
        );
    }
}

/// Parse a COP amount string ("184.300", "$1.650.000") into an integer Decimal.
fn parse_amount(s: &str) -> Decimal {
    let digits: String = s.chars().filter(|c| c.is_ascii_digit()).collect();
    digits
        .parse::<i64>()
        .map(Decimal::from)
        .unwrap_or(Decimal::ZERO)
}

/// Resolve the image media type from magic bytes, falling back to the declared
/// multipart content type. Only the four types Claude vision accepts.
fn detect_media_type(bytes: &[u8], declared: Option<&str>) -> Option<&'static str> {
    if bytes.len() >= 4 {
        if bytes.starts_with(&[0xFF, 0xD8, 0xFF]) {
            return Some("image/jpeg");
        }
        if bytes.starts_with(&[0x89, b'P', b'N', b'G']) {
            return Some("image/png");
        }
        if bytes.starts_with(b"GIF8") {
            return Some("image/gif");
        }
        if bytes.len() >= 12 && &bytes[0..4] == b"RIFF" && &bytes[8..12] == b"WEBP" {
            return Some("image/webp");
        }
    }
    match declared {
        Some(t) if t.contains("jpeg") || t.contains("jpg") => Some("image/jpeg"),
        Some(t) if t.contains("png") => Some("image/png"),
        Some(t) if t.contains("webp") => Some("image/webp"),
        Some(t) if t.contains("gif") => Some("image/gif"),
        _ => None,
    }
}

fn ext_for(media_type: &str) -> &'static str {
    match media_type {
        "image/png" => "png",
        "image/webp" => "webp",
        "image/gif" => "gif",
        _ => "jpg",
    }
}
