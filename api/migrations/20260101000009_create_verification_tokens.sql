-- ─────────────────────────────────────────────────────────────────────────────
-- Shappay — Migration 009: Verification Tokens
-- ─────────────────────────────────────────────────────────────────────────────

CREATE TABLE verification_tokens (
    id          UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    token       TEXT NOT NULL,
    email       TEXT NOT NULL,
    is_revoked  BOOLEAN NOT NULL DEFAULT false,
    is_used     BOOLEAN NOT NULL DEFAULT false,
    created_at  TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    expires_at  TIMESTAMPTZ NOT NULL
);

CREATE INDEX idx_verification_tokens_token ON verification_tokens (token);
CREATE INDEX idx_verification_tokens_email ON verification_tokens (email);
