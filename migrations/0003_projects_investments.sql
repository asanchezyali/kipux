-- Extra projects + investments, to back the Projects global screen and the
-- Investments screen. Data mirrors the prototype's data.js exactly.

-- Project summary fields used by the global Projects cards.
ALTER TABLE projects
    ADD COLUMN spent      NUMERIC(19,4) NOT NULL DEFAULT 0,
    ADD COLUMN budget     NUMERIC(19,4) NOT NULL DEFAULT 0,
    ADD COLUMN role       TEXT NOT NULL DEFAULT 'owner',
    ADD COLUMN delta      TEXT NOT NULL DEFAULT '',
    ADD COLUMN delta_good BOOLEAN NOT NULL DEFAULT TRUE,
    ADD COLUMN spark      TEXT NOT NULL DEFAULT '[]',
    ADD COLUMN sort       INT NOT NULL DEFAULT 0;

UPDATE projects
SET spent = 2640000, budget = 3650000, role = 'owner', delta = '3,2%',
    delta_good = TRUE, spark = '[12,12.4,13,12.6,14,14.8]', sort = 0
WHERE id = 'b0000000-0000-0000-0000-000000000001';

-- Third person (viewer on Viaje).
INSERT INTO users (id, name, initials, color, role) VALUES
  ('a0000000-0000-0000-0000-000000000003', 'Camila', 'CG', 'var(--c-teal)', 'viewer');

INSERT INTO projects (id, name, icon, color, currency, balance, spent, budget, role, delta, delta_good, spark, sort) VALUES
  ('b0000000-0000-0000-0000-000000000002', 'Viaje a Europa', '✈️', 'var(--c-blue)', 'EUR', 8200000,  5120000,  12000000, 'editor', '12%',  FALSE, '[12,11,10.4,9.6,9,8.2]',   1),
  ('b0000000-0000-0000-0000-000000000003', 'Personal',       '👤', 'var(--c-teal)', 'COP', 3420000,  1281000,  2000000,  'owner',  '1,1%', TRUE,  '[3,3.1,3.0,3.2,3.3,3.42]', 2);

INSERT INTO project_members (project_id, user_id, role) VALUES
  ('b0000000-0000-0000-0000-000000000002', 'a0000000-0000-0000-0000-000000000001', 'editor'),
  ('b0000000-0000-0000-0000-000000000002', 'a0000000-0000-0000-0000-000000000002', 'editor'),
  ('b0000000-0000-0000-0000-000000000002', 'a0000000-0000-0000-0000-000000000003', 'viewer'),
  ('b0000000-0000-0000-0000-000000000003', 'a0000000-0000-0000-0000-000000000001', 'owner');

-- Investment positions (Hogar).
CREATE TABLE investments (
    id         UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    project_id UUID NOT NULL REFERENCES projects(id) ON DELETE CASCADE,
    name       TEXT NOT NULL,
    asset_type TEXT NOT NULL CHECK (asset_type IN ('stock','crypto','fixed','biz')),
    icon       TEXT NOT NULL,
    platform   TEXT NOT NULL,
    basis      NUMERIC(19,4) NOT NULL,
    value      NUMERIC(19,4) NOT NULL,
    src        TEXT NOT NULL CHECK (src IN ('auto','calc','manual')),
    flows      INT NOT NULL,
    sort       INT NOT NULL DEFAULT 0
);

INSERT INTO investments (project_id, name, asset_type, icon, platform, basis, value, src, flows, sort) VALUES
  ('b0000000-0000-0000-0000-000000000001', 'AAPL',            'stock',  '🍎', 'Robinhood',     3100000,  3780000,  'auto',   6, 0),
  ('b0000000-0000-0000-0000-000000000001', 'Bitcoin',         'crypto', '₿',  'Binance',       2400000,  2822000,  'auto',   4, 1),
  ('b0000000-0000-0000-0000-000000000001', 'CDT Bancolombia', 'fixed',  '🏦', '12m · 8% E.A.', 5000000,  5125000,  'calc',   1, 2),
  ('b0000000-0000-0000-0000-000000000001', 'Panadería',       'biz',    '🥐', '50% propiedad', 12000000, 14500000, 'manual', 9, 3);
