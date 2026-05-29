-- ─────────────────────────────────────────────────────────────────────────────
-- Shappay — Migration 007: Audit Logs (CBN AML/CFT compliance)
-- IMPORTANT: This table is APPEND-ONLY. Never UPDATE or DELETE rows.
-- ─────────────────────────────────────────────────────────────────────────────

CREATE TYPE audit_status AS ENUM ('success', 'failure');

CREATE TABLE audit_logs (
    id          UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    user_id     UUID REFERENCES users(id),
    -- Action taken (e.g. TRANSACTION_INITIATED, LOGIN_SUCCESS, KYC_SUBMITTED)
    action      TEXT NOT NULL,
    -- Resource type (e.g. transactions, users, kyc)
    resource    TEXT NOT NULL,
    resource_id UUID,
    -- Sanitized payload (no PII/PAN in plaintext)
    payload     JSONB,
    ip_address  TEXT,
    user_agent  TEXT,
    status      audit_status NOT NULL DEFAULT 'success',
    created_at  TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

-- Prevent updates and deletes on this table via rule
CREATE RULE audit_no_update AS ON UPDATE TO audit_logs DO INSTEAD NOTHING;
CREATE RULE audit_no_delete AS ON DELETE TO audit_logs DO INSTEAD NOTHING;

CREATE INDEX idx_audit_user_id    ON audit_logs (user_id);
CREATE INDEX idx_audit_action     ON audit_logs (action);
CREATE INDEX idx_audit_resource   ON audit_logs (resource, resource_id);
CREATE INDEX idx_audit_created_at ON audit_logs (created_at DESC);
