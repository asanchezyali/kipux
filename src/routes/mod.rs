pub mod auth;
pub mod dashboard;
pub mod events;
pub mod invites;
pub mod manage;
pub mod modals;
pub mod projects;
pub mod receipts;
pub mod screens;
pub mod tx;

use axum::extract::DefaultBodyLimit;
use axum::http::{header, HeaderValue};
use axum::routing::{get, post};
use axum::Router;
use axum_login::{login_required, AuthManagerLayer};
use tower_http::services::{ServeDir, ServeFile};
use tower_http::set_header::SetResponseHeaderLayer;
use tower_http::trace::TraceLayer;
use tower_sessions_sqlx_store::PostgresStore;

use crate::auth::Backend;
use crate::state::AppState;

pub fn router(state: AppState, auth_layer: AuthManagerLayer<Backend, PostgresStore>) -> Router {
    // During development, tell browsers to revalidate assets on every load so a
    // stale cached app.js/app.css can't linger after a change.
    let assets = Router::new()
        .nest_service("/assets", ServeDir::new("assets"))
        .layer(SetResponseHeaderLayer::overriding(
            header::CACHE_CONTROL,
            HeaderValue::from_static("no-cache"),
        ));

    // Everything here requires a logged-in session; unauthenticated → /login.
    let protected = Router::new()
        .route("/", get(dashboard::index))
        .route("/transactions", get(screens::transactions).post(tx::create))
        .route(
            "/budgets",
            get(screens::budgets).post(manage::create_budget),
        )
        .route("/budgets/{cat}/delete", post(manage::delete_budget))
        .route("/investments", get(screens::investments))
        .route("/projects", get(screens::projects).post(projects::create))
        .route("/projects/{id}/select", get(projects::select))
        .route(
            "/accounts",
            get(manage::accounts).post(manage::create_account),
        )
        .route("/accounts/{id}/delete", post(manage::delete_account))
        .route(
            "/categories",
            get(manage::categories).post(manage::create_category),
        )
        .route("/categories/{key}/delete", post(manage::delete_category))
        .route("/receipts", get(receipts::page).post(receipts::upload))
        .route("/receipts/{id}/confirm", post(receipts::confirm))
        .layer(DefaultBodyLimit::max(10 * 1024 * 1024))
        .route("/modals/quick-add", get(modals::quick_add))
        .route("/modals/new-project", get(modals::new_project))
        .route("/modals/invite", get(invites::modal))
        .route("/invites", post(invites::create))
        .route("/invite/{token}", get(invites::show))
        .route("/invite/{token}/accept", post(invites::accept))
        .route("/events", get(events::stream))
        .route_layer(login_required!(Backend, login_url = "/login"));

    Router::new()
        .merge(protected)
        .route("/login", get(auth::login_form).post(auth::login))
        .route("/signup", get(auth::signup_form).post(auth::signup))
        .route("/logout", get(auth::logout))
        // PWA files served at root scope (public).
        .route_service("/sw.js", ServeFile::new("assets/sw.js"))
        .route_service("/manifest.json", ServeFile::new("assets/manifest.json"))
        .merge(assets)
        .layer(auth_layer)
        .layer(TraceLayer::new_for_http())
        .with_state(state)
}
