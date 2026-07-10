# kipux — Finanzas

[![CI](https://github.com/asanchezyali/kipux/actions/workflows/ci.yml/badge.svg)](https://github.com/asanchezyali/kipux/actions/workflows/ci.yml)

Collaborative-finance app (Rust · Axum · Maud · HTMX · Tailwind · Postgres).
This first slice reproduces the prototype's **desktop shell + Dashboard**
(`Finances/finanzas/`) as a real, responsive, server-rendered app.

## Prerequisites
- Rust (stable) — <https://rustup.rs>
- Docker (for local Postgres)
- Tailwind standalone CLI — the `./tailwindcss` binary is already vendored here.

## Run

```bash
# 1. Start Postgres (docker-compose.yml → postgres:16, db/user/pass = kipux)
docker compose up -d

# 2. Build the CSS once (or use --watch while developing)
./tailwindcss -i assets/input.css -o assets/app.css --minify

# 3. Run — migrations (schema + seed) apply automatically on startup
cargo run
# → http://localhost:3000
```

Config lives in `.env` (`DATABASE_URL`, `PORT`, `RUST_LOG`); see `.env.example`.

### Tailwind watch (during development)
```bash
./tailwindcss -i assets/input.css -o assets/app.css --watch
```

## Deploy (Shuttle)
The app is a [Shuttle](https://shuttle.dev) app with managed Postgres. Local
`cargo run`/`cargo test`/CI are unchanged — the Shuttle binary
(`src/bin/shuttle.rs`) is gated behind the `shuttle` feature, which Shuttle
enables automatically on deploy. Both entry points share `kipux::build_router`.

```bash
# 1. Install the CLI + log in
curl -sSfL https://www.shuttle.dev/install | bash
shuttle login

# 2. Secrets: copy the template and add your key (Secrets*.toml is gitignored)
cp Secrets.toml.example Secrets.toml   # then edit ANTHROPIC_API_KEY

# 3. Build the CSS (committed asset, served at runtime)
./tailwindcss -i assets/input.css -o assets/app.css --minify

# 4. Deploy — Shuttle provisions a managed Postgres and injects the pool
shuttle deploy
```

- **Managed DB:** `#[shuttle_shared_db::Postgres]` injects a `PgPool`; migrations
  (schema + session store) run on startup, same as local.
- **Local via Shuttle:** `shuttle run` points at the **docker-compose Postgres**
  (`local_uri` in `src/bin/shuttle.rs`), so local development keeps its database.
- Session cookies switch to `secure` only in a real (HTTPS) deployment.

## Layout
```
assets/input.css        design system (ported from the prototype's styles.css) + Tailwind
migrations/             0001 schema, 0002 seed (exact "Hogar" mock data)
src/
  main.rs               entry: pool, migrations, router, listen
  db.rs                 runtime sqlx reads (query_as), filtered by project_id
  domain/
    money.rs            Decimal → es-CO formatting ($…, $…M)
    dashboard.rs        curated report series (trend, byCat) — later replaced by queries
    models.rs           FromRow structs
  views/
    layout.rs           responsive sidebar shell + <head>
    components.rs        KPI / sparkline / bar chart / donut / progress / chip / tx row (inline SVG)
    pages/dashboard.rs   Dashboard screen (1:1 with screens-desktop.jsx)
  routes/               router + GET / handler
```

## Notes
- **Money** is always `rust_decimal::Decimal`; `NUMERIC(19,4)` in Postgres; never `f64`.
- DB reads use runtime `sqlx::query_as` (not the compile-time macro) so `cargo build`
  does not require a live database.
- The dashboard's `trend` / `byCat` series are curated presentation rollups (they mirror
  the prototype's `data.js`); a later phase replaces them with real aggregate queries.

## Auth & Projects (Fase 1 — complete)
Login system with `axum-login` + argon2 (`password-auth`). Every app route is
gated by `login_required!` and redirects to `/login` when logged out.

- `GET/POST /login`, `GET/POST /signup`, `GET /logout`
- **CSRF**: per-session token embedded in each form, validated on POST
- **`require_member`** (`src/access.rs`): membership + role check → **403** for non-members
- **Real projects**: create (`POST /projects`), switch active project
  (`GET /projects/{id}/select`, stored in the session), seeded with default
  categories + a cash account
- **Invites**: `POST /invites` mints a shareable token link; `/invite/{token}`
  → accept → joins with the invited role (editor/viewer)
- **Multi-tenancy**: every query is scoped to the logged-in user's memberships
- **Demo login:** `valentina@kipux.app` / `finanzas`
- **Postgres-backed sessions** (`tower-sessions-sqlx-store`, `tower_sessions`
  schema created on startup) — sessions now survive server restarts.

## Core financiero (Fase 2 — complete)
- Quick-add persists **gasto / ingreso / transferencia**; balances are written
  through to accounts + project atomically. Transfers move money between two
  accounts and are **not** counted as expense.
- Transactions list with **HTMX filters** (search / category / member) returning
  the `#tx-table` fragment.
- **Accounts** CRUD (`/accounts`) and **Categories** CRUD (`/categories`) with
  delete guards (can't delete something that has movements) — Cuentas in the sidebar.

## Budgets & Dashboard (Fase 3 — complete)
- **Budgets** (`/budgets`): `spent` is computed live from expense transactions;
  status per SDD §5.2 — **ok** (<80%), **warning** (80–100% → "Cerca"), **over**
  (>100% → "Excedido"). Add/remove budgets per category with a period.
- **Dashboard** (`/`): KPIs (balance, ingresos, gastos, ahorro), the income-vs-expense
  **bar chart** and the category **donut** are all computed from real transactions;
  the overspend alert is dynamic (worst over-budget category, or "Todo en orden").
- **Global view** (`/projects`): aggregate KPIs sum the user's projects,
  **converting each to the base currency (COP)** via the `fx_rates` table
  (`domain/fx.rs`); a note appears when projects span multiple currencies.

## Real-time (Fase 4 — complete)
A `tokio::broadcast` bus (`src/sse.rs`) carries project-scoped events; `GET /events`
streams them as SSE, filtered to the viewer's active project (membership-checked).

- On a new transaction, the server renders the row and publishes `tx-added`;
  htmx (`htmx-ext-sse`) prepends it into `#tx-rows` in every open session — no refresh.
- If the transaction pushes a budget over 100%, a `budget-alert` toast is pushed
  into `#toast-root`.
- Verified: with two sessions open, a transaction created in one appears live in the
  other, and the overspend toast arrives over SSE.

## PWA & Offline (Fase 5 — complete)
- `manifest.json` (name, standalone, 192/512 icons, theme color) + `apple-touch-icon`,
  served with the service worker at root scope (`/sw.js`, `/manifest.json`) → installable.
- **Service worker** (`assets/sw.js`): precaches the shell + assets, network-first for
  navigations (offline falls back to cache), cache-first for assets.
- **Offline transaction queue**: when `POST /transactions` fails offline, the SW stores
  the request in IndexedDB and confirms "Guardado sin conexión". `assets/pwa.js` drains
  the queue on `online`/`load`, re-POSTing each so it syncs when the connection returns.
- Responsive: the sidebar collapses under 860px.

## Recibos por foto (Fase 6 — complete)
Upload a receipt photo (`/receipts`) and Claude vision parses it into editable
line items; confirming creates one **expense** transaction per item.

- **Claude Messages API** over raw `reqwest` (no official Rust SDK) —
  `src/services/claude.rs`. Model `claude-haiku-4-5` (fast multimodal); the
  base64 image is sent with a strict `output_config.format` JSON schema so the
  reply is guaranteed valid JSON (money as strings → `Decimal` at the edge).
- **`ANTHROPIC_API_KEY`** lives only in the gitignored `.env` (see
  `.env.example`); it is never committed, logged, or sent to the browser. When
  unset, the app still runs and the Recibos screen shows a "not configured" note.
- The uploaded image is stored under `uploads/` (gitignored); receipts and their
  items persist in `receipts` / `receipt_items` (migration `0008`).
- **Editable review**: description, **per-item category** (pre-guessed from the
  description via keywords), and amount per item; add/remove rows; one account
  for the receipt; and a **live item-sum** validated against the parsed total
  ("✓ Cuadra" / "No coincide"). Confirming creates one expense transaction per
  item with its own category, tagged `flag='recibo'`, appearing live over SSE
  in open Transactions views.

## Screens
- `/` — Dashboard · `/transactions` · `/budgets` · `/investments`
- `/projects` — global Projects view · `/accounts` · `/categories` · `/receipts`

The project switcher ("Hogar ▾") opens a popover; "+ Invitar" opens the invite modal.

## Testing
Integration tests use `#[sqlx::test]` (each gets a clean, migrated DB):
```bash
DATABASE_URL=postgres://kipux:kipux@localhost:5432/kipux cargo test
```
Covers: password login, duplicate-email rejection, `require_member` 403, project
seeding, write-through balances + cross-project rejection, transfer-not-expense,
and invite→role.

## Not yet built (follow-ups)
Category subcategories, email delivery for invites, Monthly Review modal, voice
entry, live FX-rate refresh (rates are currently a static seed), and deploy.
Per-project balances still display integer/COP-formatted; only the cross-project
aggregate is currency-converted.
