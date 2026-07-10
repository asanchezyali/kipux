-- Budget period (SDD §4). Spent is now computed from transactions, not stored.
ALTER TABLE budgets ADD COLUMN period TEXT NOT NULL DEFAULT 'monthly';
