# kipux — Finanzas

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

## Auth (Fase 1)
Login system with `axum-login` + argon2 (`password-auth`). Every app route is
gated by `login_required!` and redirects to `/login` when logged out. Sessions
are held in an in-memory store (see Cargo.toml note — the Postgres session store
has no release compatible with axum-login 0.18's tower-sessions yet).

- `GET/POST /login`, `GET/POST /signup`, `GET /logout`
- CSRF: per-session token embedded in each form, validated on POST
- Multi-tenancy: queries are scoped to the logged-in user's project memberships
  (`db::default_project(pool, user_id)`, `db::projects_all(pool, user_id)`)
- **Demo login:** `valentina@kipux.app` / `finanzas` (passwords for the seeded
  users are set at startup by `auth::ensure_demo_passwords`)
- New sign-ups join the shared demo "Hogar" project so the app isn't empty

## Screens
- `/` — Dashboard
- `/transactions` — Transactions (full table; filters are static until the HTMX phase)
- `/budgets` — Budgets (overview + category cards)
- `/investments` — Investments (KPIs, area chart, donut, positions)
- `/projects` — global Projects view (aggregate KPIs + project cards)

Sidebar nav links these; the project switcher (the "Hogar ▾" button) opens a
popover with the project list (balance + active ✓), "Crear proyecto" (new-project
modal), and "Ver todos los proyectos →" (`/projects`). Toggle/outside-close wired
in `assets/app.js`.

### Modals (HTMX + Alpine)
- `GET /modals/quick-add` — new-transaction modal (from "+ Entrada rápida" and Transactions "+ Nueva")
- `GET /modals/new-project` — new-project modal (from Projects "+ Nuevo proyecto" and the create card)

Loaded on demand via HTMX into `#modal-root`; single-select pickers (category /
icon / color) are wired by `assets/app.js` via `data-pick` groups; close removes
the `[data-modal]` overlay.

## Not yet built (follow-ups)
Monthly Review modal, mobile view + sheets, live filtering / per-project
switching, form submission (modals are visual only), auth/sessions/CSRF, SSE,
PWA, deploy.
