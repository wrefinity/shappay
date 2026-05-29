-- ─────────────────────────────────────────────────────────────────────────────
-- Shappay — Migration 004: NQR QR Codes
-- ─────────────────────────────────────────────────────────────────────────────

-- NQR Point of Initiation Method per CBN NQR spec
CREATE TYPE qr_type AS ENUM ('static', 'dynamic');

CREATE TABLE qr_codes (
    id              UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    user_id         UUID NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    account_id      UUID NOT NULL REFERENCES accounts(id) ON DELETE CASCADE,
    -- 'static'=11 (reusable) | 'dynamic'=12 (single-use, amount pre-set)
    qr_type         qr_type NOT NULL,
    -- Full NQR EMV payload string (TLV encoded per CBN NQR spec)
    payload         TEXT NOT NULL,
    -- Cached PNG base64 image
    image_base64    TEXT,
    -- Dynamic QR: amount in kobo
    amount_kobo     BIGINT,
    narration       TEXT,
    is_active       BOOLEAN NOT NULL DEFAULT true,
    -- NULL = never expires (static), SET = expires (dynamic)
    expires_at      TIMESTAMPTZ,
    scan_count      INT NOT NULL DEFAULT 0,
    created_at      TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX idx_qr_codes_user_id    ON qr_codes (user_id);
CREATE INDEX idx_qr_codes_active     ON qr_codes (user_id, is_active, qr_type);
CREATE INDEX idx_qr_codes_expires_at ON qr_codes (expires_at) WHERE is_active = true;
