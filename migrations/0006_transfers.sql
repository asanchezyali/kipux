-- Transfers: a kind on transactions + a transfers table (SDD §4). A transfer
-- moves money between two accounts of the same project and is NOT an expense.

ALTER TABLE transactions ADD COLUMN kind TEXT NOT NULL DEFAULT 'expense';
ALTER TABLE transactions ALTER COLUMN cat DROP NOT NULL;

UPDATE transactions SET kind = CASE WHEN cat = 'ingreso' THEN 'income' ELSE 'expense' END;

CREATE TABLE transfers (
    transaction_id  UUID PRIMARY KEY REFERENCES transactions(id) ON DELETE CASCADE,
    from_account_id UUID NOT NULL REFERENCES accounts(id),
    to_account_id   UUID NOT NULL REFERENCES accounts(id)
);
