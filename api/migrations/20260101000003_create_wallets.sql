-- ─────────────────────────────────────────────────────────────────────────────
-- Shappay — Migration 003: Wallets
-- ─────────────────────────────────────────────────────────────────────────────

CREATE TABLE wallets (
    id                  UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    user_id             UUID NOT NULL UNIQUE REFERENCES users(id) ON DELETE CASCADE,
    -- ALL monetary values stored in KOBO (integer) — never use float/numeric
    balance_kobo        BIGINT NOT NULL DEFAULT 0 CHECK (balance_kobo >= 0),
    locked_balance_kobo BIGINT NOT NULL DEFAULT 0 CHECK (locked_balance_kobo >= 0),
    currency            TEXT NOT NULL DEFAULT 'NGN',
    is_frozen           BOOLEAN NOT NULL DEFAULT false,
    created_at          TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at          TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX idx_wallets_user_id ON wallets (user_id);
