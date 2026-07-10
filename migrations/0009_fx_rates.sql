-- Multi-currency FX. Per-currency conversion rate to the base currency (COP),
-- used to aggregate balances across projects of different currencies in the
-- global Projects view. `rate_to_cop` = COP per 1 unit of `currency`.
--
-- (Static seed rates; a later phase can refresh them from a rate provider.)

CREATE TABLE fx_rates (
    currency    TEXT PRIMARY KEY,
    rate_to_cop NUMERIC(19,6) NOT NULL
);

INSERT INTO fx_rates (currency, rate_to_cop) VALUES
    ('COP', 1),
    ('USD', 4000),
    ('EUR', 4300),
    ('MXN', 230);
