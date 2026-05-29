-- ─────────────────────────────────────────────────────────────────────────────
-- Shappay — Migration 005: Transactions
-- ─────────────────────────────────────────────────────────────────────────────

CREATE TYPE transaction_type AS ENUM (
    'nip_transfer',
    'wallet_transfer',
    'wallet_funding',
    'wallet_withdrawal',
    'qr_payment',
    'reversal'
);

CREATE TYPE transaction_status AS ENUM (
    'pending',
    'processing',
    'success',
    'failed',
    'reversed',
    'disputed'
);

CREATE TABLE transactions (
    id                      UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    -- CBN NIP reference format: YYYYMMDD + institution code + unique suffix
    reference               TEXT NOT NULL UNIQUE,
    -- Client-side idempotency key (UUID)
    idempotency_key         TEXT NOT NULL UNIQUE,
    sender_id               UUID NOT NULL REFERENCES users(id),
    receiver_id             UUID REFERENCES users(id),
    -- Amount in kobo (integer only — CBN compliance)
    amount_kobo             BIGINT NOT NULL CHECK (amount_kobo > 0),
    currency                TEXT NOT NULL DEFAULT 'NGN',
    transaction_type        transaction_type NOT NULL,
    status                  transaction_status NOT NULL DEFAULT 'pending',
    source_account_number   TEXT NOT NULL,
    source_bank_code        TEXT NOT NULL,
    dest_account_number     TEXT NOT NULL,
    dest_bank_code          TEXT NOT NULL,
    narration               TEXT,
    -- QR code that triggered this transaction (if any)
    qr_code_id              UUID REFERENCES qr_codes(id),
    -- NIBSS NIP session identifier
    nip_session_id          TEXT,
    -- Raw gateway response (NIBSS/bank JSON)
    gateway_metadata        JSONB,
    -- Failure reason (CBN response code + message)
    failure_reason          TEXT,
    reversed_at             TIMESTAMPTZ,
    created_at              TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    completed_at            TIMESTAMPTZ
);

CREATE INDEX idx_transactions_sender_id        ON transactions (sender_id);
CREATE INDEX idx_transactions_receiver_id      ON transactions (receiver_id);
CREATE INDEX idx_transactions_reference        ON transactions (reference);
CREATE INDEX idx_transactions_idempotency_key  ON transactions (idempotency_key);
CREATE INDEX idx_transactions_status           ON transactions (status);
CREATE INDEX idx_transactions_created_at       ON transactions (created_at DESC);
-- Index for daily limit calculation (very hot query)
CREATE INDEX idx_transactions_daily_limit      ON transactions (sender_id, status, created_at DESC);
