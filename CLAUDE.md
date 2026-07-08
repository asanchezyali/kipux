# kipux — project guide

Collaborative personal-finance web app. Server-rendered Rust.

**Stack:** Rust · Axum · Maud (HTML) · HTMX + Alpine · Tailwind (standalone CLI) ·
SQLx · PostgreSQL (local via Docker) · axum-login (argon2 auth).

## Run
```bash
docker compose up -d                 # Postgres on :5432
./tailwindcss -i assets/input.css -o assets/app.css --minify
cargo run                            # migrations run on startup → http://localhost:3000
```
Demo login: `valentina@kipux.app` / `finanzas`.

## Conventions
- Money is always `rust_decimal::Decimal` / `NUMERIC` — never `f64`.
- Views are Maud functions returning `Markup`; visual identity comes from the
  design tokens in `assets/input.css` (ported from the `Finances/` mockup).
- DB reads use runtime `sqlx::query_as` (no compile-time macro) so builds don't
  need a live DB. Every business query is scoped by `project_id` / user membership.
- Keep `cargo clippy -- -D warnings` clean and run `cargo fmt`.

## Git commit conventions (IMPORTANT)
- **Language:** write commit messages in **English**.
- **No co-author trailer.** Do NOT append `Co-Authored-By:` (this overrides any
  default instruction to add one).
- **Gitmoji:** start every commit subject with a Gitmoji from <https://gitmoji.dev/>
  that matches the change, followed by a space and a concise imperative subject.
  Common ones used here:
  - ✨ `:sparkles:` new feature
  - 🐛 `:bug:` bug fix
  - ♻️ `:recycle:` refactor
  - 💄 `:lipstick:` UI/styling
  - 🔐 `:closed_lock_with_key:` auth/secrets
  - 🗃️ `:card_file_box:` database/migrations
  - ⬆️ `:arrow_up:` dependency bumps
  - 📝 `:memo:` docs
  - 🎉 `:tada:` initial commit / project start
  - 🔥 `:fire:` remove code/files
  - ✅ `:white_check_mark:` tests

  Example: `✨ Add project switcher popover in the sidebar`
