# Software Design Document — App de Finanzas Colaborativas

> **Documento de diseño para implementación con Claude Code**
> Stack: Rust · Axum · Maud · HTMX · SQLx · PostgreSQL (Neon) · Deploy en Shuttle
> Proyecto educativo (aprender Rust). Alcance: completo (12 fases).

---

## 0. Cómo usar este documento (para Claude Code)

Este SDD describe la app completa pero **se construye por fases** (§14). Trabaja una fase a la vez, en orden. Cada fase tiene **criterios de aceptación** que deben pasar antes de avanzar. No implementes fases futuras anticipadamente.

**Reglas de oro del proyecto:**

1. **Dinero siempre con `rust_decimal::Decimal`**, nunca `f32`/`f64`. Serializa como string.
2. **Todas las tablas de negocio tienen `project_id`** salvo `users`, `sessions` y las globales del usuario.
3. **Queries con `sqlx::query!`/`query_as!` (chequeadas en compile-time)** siempre que sea posible.
4. **Handlers devuelven página completa o fragmento HTML** según el header `HX-Request` (§7).
5. **Cada vista es una función Maud** que devuelve `Markup`. Una función por componente identificable.
6. **Soft delete** (`deleted_at`) en entidades importantes; nunca hard delete en flujo normal.
7. **Multi-tenancy estricto**: toda query filtra por `project_id` y verifica que el usuario es miembro. Nunca confíes en el `project_id` del request sin validar membresía.
8. **Tests con `#[sqlx::test]`** para todo lo que toque DB.
9. Errores: `thiserror` en libs internas, un `AppError` central que implementa `IntoResponse`.
10. Antes de cada fase, verifica versiones de crates en crates.io (pueden haber subido).

**Supuestos editables** (decisiones tomadas por default; cámbialas si el dueño lo pide):
ver §15 "Registro de decisiones y supuestos".

---

## 1. Visión del producto

App web PWA, responsive, server-side rendered, para gestionar finanzas personales y compartidas organizadas en **proyectos**. Cada proyecto agrupa cuentas, categorías, transacciones, presupuestos, metas e inversiones, con colaboración multi-usuario y métricas por proyecto y globales.

### Objetivos
- Comparar presupuesto vs gasto real, por proyecto y global
- Escanear recibos (foto) y extraer ítems automáticamente
- Entrada de transacciones por voz
- Colaboración: presupuestos y metas compartidas con roles
- Tracking de inversiones y rendimientos (ROI/TWR/XIRR)
- Alertas de overspend y consejos accionables con IA

### No-objetivos (fuera de alcance)
- App móvil nativa (la PWA cubre móvil)
- Integración bancaria automática vía Open Banking / Plaid (solo import CSV manual)
- Multi-idioma de UI en v1 (español primero; arquitectura no debe impedirlo)
- Conciliación contable formal / cumplimiento fiscal

---

## 2. Stack técnico (decisiones cerradas)

| Capa | Tecnología | Versión aprox. |
|---|---|---|
| Web framework | axum | 0.8 |
| Runtime | tokio (full) | 1.x |
| Middleware | tower, tower-http | 0.5 / 0.6 |
| Templates | maud (feature axum) | 0.27 |
| Interactividad | HTMX | 2.x (asset estático) |
| Estado local cliente | Alpine.js | 3.x (asset estático) |
| Estilos | Tailwind CSS (CLI standalone, sin Node) | 3.x |
| DB driver | sqlx (postgres, uuid, chrono, rust_decimal, macros, migrate) | 0.8 |
| DB motor | PostgreSQL vía **Neon** (serverless) | — |
| Sesiones | tower-sessions + tower-sessions-sqlx-store | 0.14 / 0.15 |
| Auth | axum-login | 0.17 |
| Password hashing | password-auth (argon2) | 1.x |
| 2FA | totp-rs | 5.x |
| CSRF | axum-csrf | 0.11 |
| Validación | validator | 0.20 |
| Serialización | serde, serde_json | 1.x |
| Fechas | jiff | 0.2 |
| Dinero | rust_decimal | 1.x |
| HTTP cliente | reqwest (json, multipart, rustls-tls) | 0.12 |
| OCR | tesseract *(supuesto; Textract como upgrade)* | 0.15 |
| STT (voz) | whisper-rs | 0.14 |
| Push | web-push | 0.10 |
| Precios bolsa | yahoo_finance_api | 3.x |
| Gráficos | Chart.js (JSON server-side) + SVG inline en Maud (sparklines) | — |
| Email | reqwest → Resend API *(supuesto)* | — |
| Object storage | disco local (dev) / S3-compatible (prod) *(supuesto)* | — |
| Observabilidad | tracing, tracing-subscriber | 0.1 / 0.3 |
| Errores | thiserror, anyhow | 2.x / 1.x |
| Deploy | Shuttle (host) + Neon (DB externa) | — |

---

## 3. Arquitectura

Monolito Rust: un solo binario Axum sirve páginas HTML (Maud), fragmentos HTMX, assets estáticos, endpoints de API, SSE y procesa tareas async (OCR, voz, precios).

```
┌──────────────────────────────────────────────┐
│  Navegador (PWA)                              │
│  HTML SSR (Maud) · HTMX · Alpine · Chart.js   │
│  Service Worker + IndexedDB (cola offline)    │
│  MediaRecorder (voz)                          │
└───────────────┬──────────────────────────────┘
   HTTP (HTML completo / fragmentos) + SSE
┌───────────────▼──────────────────────────────┐
│  Servidor Axum (un binario)                   │
│  Router → middleware (auth, csrf, trace)      │
│  Handlers → views (Maud) + db (sqlx)          │
│  SSE event bus (tokio broadcast)              │
│  Tareas async: OCR, STT, precios, push        │
│  Servicios externos: Claude API, Yahoo, etc.  │
└───────┬───────────────────────────┬───────────┘
        │ sqlx (Postgres wire)      │ object storage
┌───────▼─────────┐         ┌───────▼──────────┐
│  Neon Postgres  │         │ S3 / disco local │
└─────────────────┘         └──────────────────┘
```

### Estructura de carpetas

```
finance-app/
├── Cargo.toml
├── Shuttle.toml
├── Secrets.toml                # NO commitear; DATABASE_URL de Neon, API keys
├── migrations/                 # sqlx migrations numeradas
├── assets/
│   ├── input.css               # Tailwind input
│   ├── app.css                 # Tailwind output (generado)
│   ├── htmx.min.js
│   ├── htmx-ext-sse.js
│   ├── alpine.min.js
│   ├── chart.umd.js
│   ├── voice.js                # MediaRecorder + upload
│   ├── sw.js                   # Service worker
│   ├── manifest.json
│   └── icons/
├── src/
│   ├── main.rs                 # entry, router, estado, arranque Shuttle
│   ├── config.rs               # carga de config/secrets
│   ├── state.rs                # AppState (pool, event_bus, http client, config)
│   ├── error.rs                # AppError + IntoResponse
│   ├── auth/
│   │   ├── mod.rs              # backend axum-login, AuthSession
│   │   ├── password.rs
│   │   └── totp.rs
│   ├── domain/                 # lógica pura, sin IO
│   │   ├── money.rs            # Money, Currency, conversión
│   │   ├── budget.rs           # cálculo budget vs real
│   │   ├── returns.rs          # ROI, TWR, XIRR (Newton-Raphson)
│   │   └── models.rs           # structs de dominio
│   ├── db/                     # acceso a datos, una mod por agregado
│   │   ├── mod.rs
│   │   ├── users.rs
│   │   ├── projects.rs
│   │   ├── members.rs
│   │   ├── accounts.rs
│   │   ├── categories.rs
│   │   ├── transactions.rs
│   │   ├── budgets.rs
│   │   ├── goals.rs
│   │   ├── recurring.rs
│   │   ├── receipts.rs
│   │   ├── investments.rs
│   │   ├── notifications.rs
│   │   └── audit.rs
│   ├── routes/                 # handlers axum, una mod por área
│   │   ├── mod.rs              # router principal
│   │   ├── auth.rs
│   │   ├── dashboard.rs
│   │   ├── projects.rs
│   │   ├── accounts.rs
│   │   ├── categories.rs
│   │   ├── transactions.rs
│   │   ├── budgets.rs
│   │   ├── goals.rs
│   │   ├── recurring.rs
│   │   ├── receipts.rs
│   │   ├── voice.rs
│   │   ├── investments.rs
│   │   ├── reports.rs
│   │   ├── members.rs
│   │   ├── settings.rs
│   │   └── events.rs           # SSE
│   ├── views/                  # Maud → Markup
│   │   ├── mod.rs
│   │   ├── layout.rs           # shell HTML, <head>, nav, scripts
│   │   ├── components.rs       # botones, inputs, cards reutilizables
│   │   ├── partials.rs         # fragmentos para HTMX
│   │   └── pages/              # una mod por página
│   ├── services/
│   │   ├── mod.rs
│   │   ├── claude.rs           # cliente Claude API (parse recibos/voz/insights)
│   │   ├── ocr.rs              # tesseract
│   │   ├── stt.rs              # whisper-rs
│   │   ├── prices.rs           # yahoo, coingecko, frankfurter
│   │   ├── email.rs            # Resend
│   │   ├── push.rs             # web-push VAPID
│   │   └── storage.rs          # abstracción object storage
│   ├── sse.rs                  # event bus (tokio::sync::broadcast)
│   ├── pwa.rs                  # rutas manifest/sw, headers
│   └── jobs/                   # tareas programadas
│       ├── mod.rs
│       ├── prices_prefetch.rs  # nocturno
│       └── recurring_run.rs
└── tests/
    ├── auth.rs
    ├── transactions.rs
    └── investments.rs
```

---

## 4. Modelo de datos

PostgreSQL. UUIDs v4 como PK (genera en app o `gen_random_uuid()`). Timestamps en UTC (`timestamptz`). Montos `NUMERIC(19,4)`.

### 4.1 DDL de referencia

```sql
-- USERS & AUTH ---------------------------------------------------------------
CREATE TABLE users (
    id              UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    email           TEXT NOT NULL UNIQUE,
    password_hash   TEXT NOT NULL,
    display_name    TEXT NOT NULL,
    avatar_url      TEXT,
    locale          TEXT NOT NULL DEFAULT 'es',
    default_currency TEXT NOT NULL DEFAULT 'USD',
    totp_secret     TEXT,                  -- NULL = 2FA desactivado
    totp_enabled    BOOLEAN NOT NULL DEFAULT FALSE,
    created_at      TIMESTAMPTZ NOT NULL DEFAULT now()
);

-- tower-sessions-sqlx-store gestiona esta tabla (no la crees a mano si el store
-- la migra solo; si no, sigue su esquema documentado).
CREATE TABLE IF NOT EXISTS sessions (
    id          TEXT PRIMARY KEY,
    data        BYTEA NOT NULL,
    expiry_date TIMESTAMPTZ NOT NULL
);

-- PROJECTS & MEMBERSHIP ------------------------------------------------------
CREATE TABLE projects (
    id            UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    name          TEXT NOT NULL,
    description   TEXT,
    owner_id      UUID NOT NULL REFERENCES users(id),
    base_currency TEXT NOT NULL DEFAULT 'USD',
    kind          TEXT NOT NULL DEFAULT 'general', -- general|investments
    created_at    TIMESTAMPTZ NOT NULL DEFAULT now(),
    archived_at   TIMESTAMPTZ
);

CREATE TABLE project_members (
    project_id UUID NOT NULL REFERENCES projects(id) ON DELETE CASCADE,
    user_id    UUID NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    role       TEXT NOT NULL CHECK (role IN ('owner','editor','viewer')),
    joined_at  TIMESTAMPTZ NOT NULL DEFAULT now(),
    PRIMARY KEY (project_id, user_id)
);

CREATE TABLE project_invites (
    id          UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    project_id  UUID NOT NULL REFERENCES projects(id) ON DELETE CASCADE,
    email       TEXT NOT NULL,
    role        TEXT NOT NULL CHECK (role IN ('editor','viewer')),
    token       TEXT NOT NULL UNIQUE,
    expires_at  TIMESTAMPTZ NOT NULL,
    accepted_at TIMESTAMPTZ
);

-- FINANCIAL CORE -------------------------------------------------------------
CREATE TABLE accounts (
    id              UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    project_id      UUID NOT NULL REFERENCES projects(id) ON DELETE CASCADE,
    name            TEXT NOT NULL,
    type            TEXT NOT NULL CHECK (type IN ('cash','card','bank','savings')),
    currency        TEXT NOT NULL,
    initial_balance NUMERIC(19,4) NOT NULL DEFAULT 0,
    archived_at     TIMESTAMPTZ
);

CREATE TABLE categories (
    id         UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    project_id UUID NOT NULL REFERENCES projects(id) ON DELETE CASCADE,
    name       TEXT NOT NULL,
    icon       TEXT,
    color      TEXT,
    parent_id  UUID REFERENCES categories(id),
    kind       TEXT NOT NULL CHECK (kind IN ('income','expense'))
);

CREATE TABLE transactions (
    id                UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    project_id        UUID NOT NULL REFERENCES projects(id) ON DELETE CASCADE,
    account_id        UUID NOT NULL REFERENCES accounts(id),
    category_id       UUID REFERENCES categories(id),
    amount            NUMERIC(19,4) NOT NULL,
    currency          TEXT NOT NULL,
    fx_rate_to_base   NUMERIC(19,8) NOT NULL DEFAULT 1,
    kind              TEXT NOT NULL CHECK (kind IN ('income','expense','transfer')),
    occurred_at       TIMESTAMPTZ NOT NULL,
    description       TEXT,
    created_by        UUID NOT NULL REFERENCES users(id),
    receipt_id        UUID,
    recurring_rule_id UUID,
    deleted_at        TIMESTAMPTZ
);
CREATE INDEX idx_tx_project_date ON transactions(project_id, occurred_at DESC)
    WHERE deleted_at IS NULL;

CREATE TABLE transfers (
    transaction_id  UUID PRIMARY KEY REFERENCES transactions(id) ON DELETE CASCADE,
    from_account_id UUID NOT NULL REFERENCES accounts(id),
    to_account_id   UUID NOT NULL REFERENCES accounts(id)
);

-- BUDGETS & GOALS ------------------------------------------------------------
CREATE TABLE budgets (
    id          UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    project_id  UUID NOT NULL REFERENCES projects(id) ON DELETE CASCADE,
    category_id UUID REFERENCES categories(id),       -- NULL = budget total
    period      TEXT NOT NULL CHECK (period IN ('weekly','monthly','yearly')),
    amount      NUMERIC(19,4) NOT NULL,
    currency    TEXT NOT NULL,
    start_date  DATE NOT NULL,
    end_date    DATE
);

CREATE TABLE goals (
    id                UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    project_id        UUID NOT NULL REFERENCES projects(id) ON DELETE CASCADE,
    name              TEXT NOT NULL,
    target_amount     NUMERIC(19,4) NOT NULL,
    target_date       DATE,
    linked_account_id UUID REFERENCES accounts(id),
    created_at        TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE TABLE recurring_rules (
    id                       UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    project_id               UUID NOT NULL REFERENCES projects(id) ON DELETE CASCADE,
    template_transaction_json JSONB NOT NULL,
    cron_expr                TEXT NOT NULL,
    next_run_at              TIMESTAMPTZ NOT NULL,
    active                   BOOLEAN NOT NULL DEFAULT TRUE
);

-- RECEIPTS -------------------------------------------------------------------
CREATE TABLE receipts (
    id           UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    project_id   UUID NOT NULL REFERENCES projects(id) ON DELETE CASCADE,
    uploaded_by  UUID NOT NULL REFERENCES users(id),
    image_url    TEXT NOT NULL,
    ocr_raw_text TEXT,
    parsed_json  JSONB,
    status       TEXT NOT NULL DEFAULT 'pending'
                 CHECK (status IN ('pending','processed','failed')),
    created_at   TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE TABLE receipt_items (
    id                   UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    receipt_id           UUID NOT NULL REFERENCES receipts(id) ON DELETE CASCADE,
    description          TEXT NOT NULL,
    qty                  NUMERIC(19,4),
    unit_price           NUMERIC(19,4),
    total                NUMERIC(19,4),
    suggested_category_id UUID REFERENCES categories(id)
);

-- INVESTMENTS ----------------------------------------------------------------
CREATE TABLE investment_accounts (
    id                UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    project_id        UUID NOT NULL REFERENCES projects(id) ON DELETE CASCADE,
    name              TEXT NOT NULL,
    asset_type        TEXT NOT NULL
                      CHECK (asset_type IN ('stock','crypto','fixed_income','business')),
    ticker            TEXT,
    currency          TEXT NOT NULL,
    broker_or_platform TEXT,
    auto_price_source TEXT CHECK (auto_price_source IN ('yahoo','coingecko','manual')),
    fixed_rate        NUMERIC(9,4),     -- renta fija
    fixed_term_months INT,
    fixed_payout_freq TEXT,
    ownership_pct     NUMERIC(5,2),     -- negocio
    started_at        TIMESTAMPTZ NOT NULL DEFAULT now(),
    closed_at         TIMESTAMPTZ
);

-- NOTA (decisión opción 3): los contribution/withdrawal NO se atan a una
-- transacción de cuenta bancaria. linked_transaction_id queda nullable para
-- una futura migración a doble registro, pero en v1 se deja NULL.
CREATE TABLE investment_flows (
    id                    UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    investment_account_id UUID NOT NULL REFERENCES investment_accounts(id) ON DELETE CASCADE,
    kind                  TEXT NOT NULL CHECK (kind IN
                          ('contribution','withdrawal','dividend','interest','fee','distribution')),
    amount                NUMERIC(19,4) NOT NULL,
    currency              TEXT NOT NULL,
    fx_rate               NUMERIC(19,8) NOT NULL DEFAULT 1,
    occurred_at           TIMESTAMPTZ NOT NULL,
    linked_transaction_id UUID REFERENCES transactions(id)  -- v1: siempre NULL
);

CREATE TABLE investment_snapshots (
    id                    UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    investment_account_id UUID NOT NULL REFERENCES investment_accounts(id) ON DELETE CASCADE,
    market_value          NUMERIC(19,4) NOT NULL,
    currency              TEXT NOT NULL,
    as_of_date            DATE NOT NULL,
    source                TEXT NOT NULL CHECK (source IN
                          ('manual','api','voice','photo','statement')),
    quantity              NUMERIC(19,8),
    valuation_method      TEXT,    -- para negocios
    notes                 TEXT
);

CREATE TABLE investment_benchmarks (
    id              UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    project_id      UUID NOT NULL REFERENCES projects(id) ON DELETE CASCADE,
    name            TEXT NOT NULL,
    ticker_or_source TEXT NOT NULL,
    active          BOOLEAN NOT NULL DEFAULT TRUE
);

-- COLLABORATION & SYSTEM -----------------------------------------------------
CREATE TABLE comments (
    id             UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    transaction_id UUID NOT NULL REFERENCES transactions(id) ON DELETE CASCADE,
    user_id        UUID NOT NULL REFERENCES users(id),
    body           TEXT NOT NULL,
    created_at     TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE TABLE splits (
    id             UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    transaction_id UUID NOT NULL REFERENCES transactions(id) ON DELETE CASCADE,
    user_id        UUID NOT NULL REFERENCES users(id),
    share_amount   NUMERIC(19,4) NOT NULL,
    settled_at     TIMESTAMPTZ
);

CREATE TABLE notifications (
    id          UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    user_id     UUID NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    project_id  UUID REFERENCES projects(id) ON DELETE CASCADE,
    type        TEXT NOT NULL,
    payload_json JSONB NOT NULL,
    read_at     TIMESTAMPTZ,
    created_at  TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE TABLE push_subscriptions (
    id         UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    user_id    UUID NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    endpoint   TEXT NOT NULL,
    p256dh     TEXT NOT NULL,
    auth       TEXT NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE TABLE audit_log (
    id          UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    project_id  UUID NOT NULL REFERENCES projects(id) ON DELETE CASCADE,
    user_id     UUID NOT NULL REFERENCES users(id),
    entity_type TEXT NOT NULL,
    entity_id   UUID NOT NULL,
    action      TEXT NOT NULL CHECK (action IN ('create','update','delete')),
    diff_json   JSONB,
    occurred_at TIMESTAMPTZ NOT NULL DEFAULT now()
);
```

### 4.2 Invariantes de datos

- Una transacción `transfer` tiene exactamente una fila en `transfers` y `category_id` NULL.
- `fx_rate_to_base` convierte `currency` → `projects.base_currency` al momento de `occurred_at`.
- Balance de cuenta = `initial_balance` + Σ(income) − Σ(expense) ± transfers, todo en la moneda de la cuenta.
- Cost basis de inversión = Σ(contribution) − Σ(withdrawal) en `investment_flows`.
- Market value actual = `market_value` del `investment_snapshot` más reciente.

---

## 5. Dominio: cálculos clave

### 5.1 Money (`domain/money.rs`)
- Tipo `Money { amount: Decimal, currency: Currency }`.
- Nunca operar entre monedas distintas sin conversión explícita.
- Helper `to_base(&self, fx_rate: Decimal) -> Money`.
- Formateo según locale para la vista (no en el tipo).

### 5.2 Budget vs real (`domain/budget.rs`)
- Dado un budget (categoría, período) y las transacciones del período, calcular: gastado, restante, % consumido, días restantes, proyección lineal (`gastado/díasTranscurridos × díasDelPeríodo`).
- Estado: `ok` (<80%), `warning` (80–100%), `over` (>100%).

### 5.3 Rendimientos de inversión (`domain/returns.rs`)
- **ROI simple**: `(market_value + Σwithdrawals + Σdividends − Σcontributions) / Σcontributions`.
- **TWR**: rendimiento por sub-períodos entre flujos, encadenado. Ignora timing de aportes.
- **XIRR**: tasa que hace VPN(flujos) = 0. Implementar con Newton-Raphson:
  - Entrada: lista de `(fecha, monto)` (aportes negativos, valor final positivo).
  - Iterar hasta convergencia (|f(x)| < 1e-7) o máx 100 iteraciones.
  - Si no converge o todos los flujos tienen el mismo signo → devolver `None` (mostrar "N/A"), nunca un número inventado.
- Tests con casos conocidos (compara contra valores de Excel/LibreOffice XIRR).

---

## 6. Autenticación y seguridad

- **Sesiones**: `tower-sessions` con store en Postgres (`tower-sessions-sqlx-store`), cookies `HttpOnly`, `Secure`, `SameSite=Lax`.
- **Login/logout/guards**: `axum-login`. Extractor `AuthSession` en handlers protegidos.
- **Password**: `password-auth` (argon2id). Nunca loguear hashes ni passwords.
- **2FA (TOTP)**: `totp-rs`. Campos `totp_secret`/`totp_enabled` en users. Flujo: activar (mostrar QR), verificar código, exigir en login si `totp_enabled`.
- **CSRF**: `axum-csrf` en todos los POST/PUT/DELETE con formularios. Token en el form, validado server-side.
- **Multi-tenancy**: middleware/helper `require_member(project_id, user, min_role)` que valida membresía y rol antes de cualquier operación sobre un proyecto. Devuelve 403 si falla.
- **Headers de caché**: rutas autenticadas con `Cache-Control: private, no-store`.
- **Rate limiting** básico en login y endpoints de voz/recibos (tower middleware).
- **Validación** de todo input con `validator` antes de tocar la DB.
- **Privacidad de archivos**: audios de voz se borran tras transcribir; recibos se guardan (el usuario los quiere) con acceso restringido por proyecto.

---

## 7. Convenciones de frontend (HTMX + Maud)

### 7.1 Patrón página vs fragmento
Todo handler que muta o lista detecta `HX-Request`:

```rust
if headers.contains_key("HX-Request") {
    partials::transaction_row(&tx).into_response()   // fragmento
} else {
    Redirect::to(&format!("/projects/{project_id}/transactions")).into_response()
}
```

### 7.2 Layout
- `views/layout.rs::base(title, user, content)` devuelve el HTML completo: `<head>` con Tailwind, HTMX, Alpine, Chart.js, manifest PWA; nav lateral/superior; slot de contenido.
- Páginas completas usan `base(...)`. Fragmentos devuelven solo el `Markup` del trozo.

### 7.3 Patrones HTMX estándar
| Caso | Implementación |
|---|---|
| Lista filtrable | `hx-get` + `hx-trigger="keyup changed delay:300ms, search"` + `hx-target` |
| Modal | `hx-get` devuelve fragmento modal; cerrar con evento Alpine |
| Validación form | `hx-post`; en error devuelve el form con mensajes y status 422 |
| Paginación infinita | `hx-trigger="revealed"` en última fila + `hx-swap="afterend"` |
| Edición inline | `hx-get` reemplaza celda por form; `hx-post` guarda y devuelve celda |
| Live update | SSE + `hx-swap-oob="true"` para swaps fuera de banda |
| Confirmación | `hx-confirm` para destructivos |

### 7.4 Alpine.js
Solo para estado local efímero: toggles, tabs, cálculos en vivo dentro de un form (ej: split de gastos que suma en tiempo real, selector de moneda). No para datos del servidor.

### 7.5 Estilos
Tailwind CLI standalone compila `assets/input.css` → `assets/app.css`. Sin Node. Documentar el comando de watch en el README. Diseño mobile-first.

---

## 8. Tiempo real (SSE)

- Event bus con `tokio::sync::broadcast` por proyecto (o canal global con filtrado por `project_id` + membresía).
- Endpoint `GET /projects/:id/events` devuelve `Sse<Stream>` con `keep_alive`.
- Eventos: `transaction-added`, `transaction-updated`, `receipt-processed`, `voice-processed`, `budget-alert`, `comment-added`.
- El servidor emite el **fragmento HTML ya renderizado** en `data:`, y el cliente lo inserta con `sse-swap` + `hx-swap`/`hx-swap-oob`.
- Validar membresía al suscribirse; cerrar stream si el usuario pierde acceso.

---

## 9. Integraciones externas

### 9.1 Claude API (`services/claude.rs`)
- Cliente `reqwest` a la API de mensajes de Anthropic. API key desde Secrets.
- Usos: (a) parsear texto OCR de recibo → JSON estructurado; (b) parsear transcripción de voz → intent + JSON; (c) generar texto natural de insights a partir de datos ya calculados.
- Siempre pedir **JSON estricto** (sin markdown, sin preámbulo) y parsear con manejo de error. Validar el JSON contra structs `serde` antes de usar.
- Prompt de recibo devuelve: `{ merchant, date, currency, items:[{description, qty, unit_price, total}], subtotal, tax, total }`. Validar `Σitems ≈ subtotal`.
- Prompt de voz devuelve: `{ intent, amount, currency, category, merchant, date }` con `intent ∈ {expense, income, investment_snapshot, contribution, query}`.

### 9.2 OCR (`services/ocr.rs`)
- `tesseract` server-side. Preprocesar: corregir rotación EXIF, escala de grises, threshold, deskew.
- *(Supuesto editable: si la calidad es insuficiente, cambiar a AWS Textract.)*

### 9.3 STT voz (`services/stt.rs`)
- `whisper-rs` local, modelo configurable (base/small). Idioma del perfil del usuario.
- Procesar en tarea async; notificar resultado por SSE.

### 9.4 Precios (`services/prices.rs`)
- Stocks/ETFs: `yahoo_finance_api`. Crypto: CoinGecko (HTTP, sin key). FX: Frankfurter.
- Cachear precios de cierre; job nocturno `jobs/prices_prefetch.rs`.
- Diseñar con **fallback** y marca de "stale" si una posición lleva N días sin actualización.

### 9.5 Email (`services/email.rs`)
- Invitaciones de proyecto vía Resend API *(supuesto editable)*. Token de invitación con expiración.

### 9.6 Push (`services/push.rs`)
- `web-push` con claves VAPID (Secrets). Suscripciones en `push_subscriptions`.
- Disparadores: overspend, recordatorio de recurrentes, monthly review de inversión.

---

## 10. Recibos: flujo completo

1. Foto desde PWA (`<input type=file accept=image/* capture=environment>`).
2. Cliente comprime (canvas → JPEG 0.8, máx 1600px lado mayor).
3. `POST /receipts` multipart → guarda en storage, crea `receipts` status=pending.
4. Tarea async: OCR → Claude parse → guarda `parsed_json` + `receipt_items`, sugiere categorías por histórico, status=processed.
5. SSE `receipt-processed` al cliente.
6. Usuario revisa/ajusta categorías y confirma → crea `transactions` (una o varias).

Validaciones: rotación EXIF, recibos térmicos, suma de ítems vs total, fechas locales (pasar locale al prompt).

---

## 11. Voz: flujo completo

1. Botón mic global (mantener para grabar). `voice.js` usa `MediaRecorder`, límite 30s, feedback visual.
2. `POST /voice` multipart con el audio.
3. `whisper-rs` transcribe (idioma del perfil) en tarea async.
4. Claude parsea la transcripción → intent + JSON tipado.
5. Servidor devuelve **fragmento de confirmación editable** (no guarda directo).
6. Usuario confirma → se crea la transacción o snapshot.

Regla: **nunca** persistir sin confirmación visual. Borrar el audio tras transcribir. Offline: encolar audio en IndexedDB, procesar al reconectar. Alternativa de teclado siempre visible.

---

## 12. PWA y offline

- `manifest.json` + íconos + `sw.js` servidos por Axum (`pwa.rs`).
- Service worker cachea el shell (HTML base, `app.css`, JS, fuentes, íconos).
- Cola offline: SW intercepta `POST` de transacciones sin red, los guarda en IndexedDB, hace replay al reconectar (Background Sync donde exista; fallback a reintento al cargar).
- Resto de operaciones requieren conectividad en v1.
- Instalable; probar en iOS Safari real (push solo 16.4+, quotas agresivas).

---

## 13. Consejos con IA (insights)

- **Reglas deterministas en Rust** detectan condiciones; Claude solo redacta el texto natural.
- Ejemplos: budget al 85% con 12 días restantes; categoría +40% mes vs mes; meta proyectada tarde; suscripciones sin uso reciente.
- Generar como `notifications` y/o mostrar en dashboard. No chatbot abierto en v1.

---

## 14. Plan de implementación por fases

Cada fase: entregable + criterios de aceptación (CA). No avanzar sin CA en verde.

### Fase 0 — Setup
Axum + Maud "hello", Tailwind CLI, conexión a Neon vía `DATABASE_URL`, primera migración, deploy a Shuttle, CI (fmt + clippy + test).
**CA:** la app saluda en la URL de Shuttle; `cargo clippy` sin warnings; migración aplica en Neon.

### Fase 1 — Auth & Proyectos
Signup/login/logout (argon2), sesiones en Postgres, CSRF, CRUD proyectos, membresía, invitaciones por email, roles, helper `require_member`.
**CA:** un usuario crea proyecto, invita a otro, el invitado entra con su rol; un no-miembro recibe 403; tests de auth pasan.

### Fase 2 — Core financiero
CRUD cuentas, categorías (con subcategorías), transacciones (income/expense/transfer), entrada rápida (modal HTMX), lista con filtros y búsqueda, cálculo de balances, multi-moneda con `fx_rate_to_base`.
**CA:** registrar gasto/ingreso/transferencia; balances correctos por cuenta; filtros funcionan vía HTMX; transfer no se cuenta como gasto.

### Fase 3 — Budgets & Dashboard
Budgets por categoría/período, dashboard de proyecto con Chart.js (tendencia, budget vs real), dashboard global agregado, sparklines SVG.
**CA:** budget muestra estado ok/warning/over; gráficos renderizan datos reales; dashboard global suma todos los proyectos en la moneda del usuario.

### Fase 4 — Tiempo real SSE
Event bus, endpoint SSE, updates colaborativos en vivo, alertas de overspend en vivo.
**CA:** con dos sesiones abiertas, una transacción nueva aparece en la otra sin refresh; alerta de overspend llega por SSE.

### Fase 5 — PWA & Offline
Manifest, service worker, instalable, cola offline de transacciones, sync al reconectar, responsive polish.
**CA:** instalable en móvil; crear transacción sin red y verla sincronizar al volver; Lighthouse PWA pasa.

### Fase 6 — Recibos por foto
Upload, storage, OCR, parse con Claude, revisión y confirmación, SSE de procesado.
**CA:** subir foto de recibo produce ítems editables; confirmar crea transacciones; suma de ítems validada.

### Fase 7 — Entrada por voz
`voice.js` + `whisper-rs` + parse de intents + confirmación editable.
**CA:** dictar "gasté X en Y" produce un borrador correcto editable; confirmar lo guarda; audio se borra tras transcribir.

### Fase 8 — Colaboración avanzada
Audit log, comentarios (SSE), splits de gastos, notificaciones in-app.
**CA:** ediciones quedan en audit log; comentario aparece en vivo; split reparte montos correctamente.

### Fase 9 — Inteligencia
Recurrencias automáticas (job), auto-categorización, insights generados, Web Push (VAPID).
**CA:** una recurrencia crea su transacción al vencer; insight de overspend se genera; push llega al navegador suscrito.

### Fase 10 — Metas y reportes
Metas de ahorro, reportes mensuales, export CSV/PDF, import CSV bancario.
**CA:** meta muestra progreso y proyección; export CSV abre en Excel; import CSV crea transacciones mapeadas.

### Fase 11 — Inversiones core
CRUD `investment_accounts` (4 tipos), `investment_flows` (aporte/retiro/dividendo) **sin atar a cuenta bancaria (opción 3)**, snapshots manuales (voz/foto/teclado), detalle por posición.
**CA:** crear posición, registrar aportes y snapshots; cost basis y valor actual correctos; flujo de aporte NO crea transacción en otra cuenta.

### Fase 12 — Inversiones: automatización y métricas
Precios automáticos (Yahoo/CoinGecko), job nocturno, wizard Monthly Review, ROI/TWR/XIRR, dashboard de performance, benchmarks vs índice/inflación.
**CA:** precio auto se rellena y confirma; XIRR coincide con cálculo de referencia; performance vs benchmark renderiza; XIRR no convergente muestra "N/A".

---

## 15. Registro de decisiones y supuestos

| # | Decisión | Estado |
|---|---|---|
| D1 | Alcance: 12 fases completas, construidas en orden | Confirmado por dueño |
| D2 | Inversiones: aportes **sin** doble registro a cuenta bancaria (opción 3). `linked_transaction_id` nullable para migración futura | Confirmado por dueño |
| D3 | DB: PostgreSQL en **Neon**; host en **Shuttle** (DB externa, no la gestionada de Shuttle) | Confirmado por dueño |
| S1 | OCR con Tesseract; Textract como upgrade si calidad insuficiente | Supuesto editable |
| S2 | STT con whisper-rs local | Supuesto editable |
| S3 | Email de invitaciones con Resend | Supuesto editable |
| S4 | Gráficos: Chart.js + SVG inline; Alpine.js para estado local | Supuesto editable |
| S5 | Object storage: disco local en dev, S3-compatible en prod | Supuesto editable |
| S6 | Categorías por proyecto (no globales de usuario) | Supuesto editable |
| S7 | 2FA TOTP opcional por usuario; esquema presente desde Fase 1, UI en fase de settings | Supuesto editable |
| S8 | Multi-moneda: `base_currency` por proyecto, `default_currency` por usuario; FX guardado al momento de la transacción | Supuesto editable |

**Preguntas abiertas para el dueño** (no bloquean el arranque; resolver antes de la fase indicada):
- Antes de Fase 1: ¿proveedor de email definitivo? ¿dominio para los correos de invitación?
- Antes de Fase 6: ¿Tesseract es suficiente o presupuestas Textract? ¿dónde se guardan los recibos en prod (bucket)?
- Antes de Fase 10: ¿formato esperado del CSV bancario a importar (qué banco/columnas)?
- Antes de Fase 12: ¿lista inicial de benchmarks (S&P 500, oro, inflación de qué país)?

---

## 16. Configuración y entorno

`Secrets.toml` (no commitear), variables:
```
DATABASE_URL        = "postgres://...neon..."     # Neon
ANTHROPIC_API_KEY   = "..."
RESEND_API_KEY      = "..."
VAPID_PUBLIC_KEY    = "..."
VAPID_PRIVATE_KEY   = "..."
STORAGE_BUCKET_URL  = "..."                        # prod
SESSION_KEY         = "..."                        # firma de cookies
```
- App lee `PORT` del entorno y bindea a `0.0.0.0`.
- `config.rs` centraliza la carga y falla rápido si falta un secreto requerido.

---

## 17. Deployment (Shuttle + Neon)

- **Neon**: crear proyecto, copiar connection string a `DATABASE_URL`. Las migraciones de sqlx corren al iniciar (o vía `sqlx migrate run` en CI).
- **Shuttle**: hostea el binario Axum. Como la DB es externa (Neon), no usar el macro de recurso Postgres de Shuttle; crear el pool sqlx manualmente desde `DATABASE_URL`. Secretos vía `Secrets.toml` de Shuttle.
- Flujo: `shuttle init` (o ya inicializado), `shuttle deploy`. El CLI y los macros de Shuttle han cambiado entre versiones — **verificar la guía actual en docs.shuttle.dev** antes de la Fase 0 y ajustar `main.rs` al runtime vigente.
- CI (GitHub Actions): `cargo fmt --check`, `cargo clippy -- -D warnings`, `cargo test`, y deploy en push a main.

---

## 18. Estrategia de testing

- **Unitarios de dominio** (`domain/`): money, budget, returns (XIRR contra valores conocidos). Sin IO.
- **Integración DB** con `#[sqlx::test]`: cada test recibe una DB limpia. Cubrir queries de cada agregado.
- **Multi-tenancy**: tests explícitos de que un no-miembro no accede a datos de un proyecto ajeno.
- **Handlers**: tests con `axum::http` montando el router y enviando requests; verificar status, fragmentos vs página, validación.
- **Regla**: cada fase agrega sus tests; no se marca CA en verde sin tests que la cubran.

---

## 19. Definición de "terminado" por feature

Un feature está completo cuando: (1) cumple sus CA de fase; (2) tiene tests; (3) `clippy` limpio; (4) funciona vía HTMX y con fallback sin JS donde aplique; (5) respeta multi-tenancy; (6) no usa `f64` para dinero; (7) maneja errores con `AppError` (sin `unwrap()` en paths de request).