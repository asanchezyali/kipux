-- Recibos por foto (SDD §14 Fase 6). An uploaded receipt image is parsed by
-- Claude vision into editable line items; confirming creates one expense
-- transaction per item. Money as NUMERIC(19,4); scoped by project_id.

CREATE TABLE receipts (
    id             UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    project_id     UUID NOT NULL REFERENCES projects(id) ON DELETE CASCADE,
    uploaded_by    UUID NOT NULL REFERENCES users(id),
    image_path     TEXT NOT NULL,
    merchant       TEXT,
    occurred_label TEXT,
    currency       TEXT,
    subtotal       NUMERIC(19,4),
    tax            NUMERIC(19,4),
    total          NUMERIC(19,4) NOT NULL DEFAULT 0,
    status         TEXT NOT NULL DEFAULT 'parsed'
                   CHECK (status IN ('parsed','confirmed')),
    created_at     TIMESTAMPTZ NOT NULL DEFAULT now()
);
CREATE INDEX idx_receipts_project ON receipts(project_id, created_at DESC);

CREATE TABLE receipt_items (
    id          UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    receipt_id  UUID NOT NULL REFERENCES receipts(id) ON DELETE CASCADE,
    description TEXT NOT NULL,
    qty         NUMERIC(19,4) NOT NULL DEFAULT 1,
    amount      NUMERIC(19,4) NOT NULL,
    sort        INT NOT NULL DEFAULT 0
);
CREATE INDEX idx_receipt_items_receipt ON receipt_items(receipt_id, sort);

-- Receipt-created transactions are tagged flag='recibo' (like voz/recurrente).
