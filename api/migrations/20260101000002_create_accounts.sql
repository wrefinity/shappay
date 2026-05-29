-- ─────────────────────────────────────────────────────────────────────────────
-- Shappay — Migration 002: Bank Accounts
-- ─────────────────────────────────────────────────────────────────────────────

CREATE TABLE accounts (
    id              UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    user_id         UUID NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    -- 3-digit CBN sort code (e.g. "058" for GTBank)
    bank_code       TEXT NOT NULL,
    bank_name       TEXT NOT NULL,
    -- 10-digit NUBAN account number
    account_number  TEXT NOT NULL,
    account_name    TEXT NOT NULL,
    is_primary      BOOLEAN NOT NULL DEFAULT false,
    -- Verified via NIBSS NIP Account Enquiry
    is_verified     BOOLEAN NOT NULL DEFAULT false,
    created_at      TIMESTAMPTZ NOT NULL DEFAULT NOW(),

    UNIQUE (user_id, account_number, bank_code)
);

CREATE INDEX idx_accounts_user_id ON accounts (user_id);
CREATE INDEX idx_accounts_primary ON accounts (user_id, is_primary);
