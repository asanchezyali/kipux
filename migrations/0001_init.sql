-- Dashboard-slice schema (Postgres). Money as NUMERIC(19,4); UUID PKs;
-- timestamptz for ordering plus an occurred_label for exact display strings.

CREATE TABLE users (
    id       UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    name     TEXT NOT NULL,
    initials TEXT NOT NULL,
    color    TEXT NOT NULL,
    role     TEXT NOT NULL
);

CREATE TABLE projects (
    id       UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    name     TEXT NOT NULL,
    icon     TEXT NOT NULL,
    color    TEXT NOT NULL,
    currency TEXT NOT NULL,
    balance  NUMERIC(19,4) NOT NULL DEFAULT 0
);

CREATE TABLE project_members (
    project_id UUID NOT NULL REFERENCES projects(id) ON DELETE CASCADE,
    user_id    UUID NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    role       TEXT NOT NULL CHECK (role IN ('owner','editor','viewer')),
    PRIMARY KEY (project_id, user_id)
);

CREATE TABLE accounts (
    id         UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    project_id UUID NOT NULL REFERENCES projects(id) ON DELETE CASCADE,
    name       TEXT NOT NULL,
    kind       TEXT NOT NULL CHECK (kind IN ('cash','card','bank','savings')),
    icon       TEXT NOT NULL,
    balance    NUMERIC(19,4) NOT NULL DEFAULT 0,
    sort       INT NOT NULL DEFAULT 0
);

CREATE TABLE categories (
    project_id UUID NOT NULL REFERENCES projects(id) ON DELETE CASCADE,
    key        TEXT NOT NULL,
    name       TEXT NOT NULL,
    icon       TEXT NOT NULL,
    color      TEXT NOT NULL,
    kind       TEXT NOT NULL CHECK (kind IN ('income','expense')),
    PRIMARY KEY (project_id, key)
);

CREATE TABLE transactions (
    id             UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    project_id     UUID NOT NULL REFERENCES projects(id) ON DELETE CASCADE,
    cat            TEXT NOT NULL,
    descr          TEXT NOT NULL,
    account_id     UUID NOT NULL REFERENCES accounts(id),
    who            UUID NOT NULL REFERENCES users(id),
    amount         NUMERIC(19,4) NOT NULL,
    occurred_at    TIMESTAMPTZ NOT NULL,
    occurred_label TEXT NOT NULL,
    flag           TEXT,
    sort           INT NOT NULL DEFAULT 0,
    deleted_at     TIMESTAMPTZ,
    FOREIGN KEY (project_id, cat) REFERENCES categories(project_id, key)
);
CREATE INDEX idx_tx_project_sort ON transactions(project_id, sort) WHERE deleted_at IS NULL;

CREATE TABLE budgets (
    project_id UUID NOT NULL REFERENCES projects(id) ON DELETE CASCADE,
    cat        TEXT NOT NULL,
    budget     NUMERIC(19,4) NOT NULL,
    spent      NUMERIC(19,4) NOT NULL,
    sort       INT NOT NULL DEFAULT 0,
    PRIMARY KEY (project_id, cat),
    FOREIGN KEY (project_id, cat) REFERENCES categories(project_id, key)
);
