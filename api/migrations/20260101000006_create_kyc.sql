-- ─────────────────────────────────────────────────────────────────────────────
-- Shappay — Migration 006: KYC Records
-- ─────────────────────────────────────────────────────────────────────────────

CREATE TYPE document_type AS ENUM (
    'national_id',
    'international_passport',
    'drivers_license',
    'voters_card'
);

CREATE TYPE kyc_document_status AS ENUM (
    'not_submitted',
    'pending',
    'approved',
    'rejected'
);

CREATE TABLE kyc_records (
    id                  UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    user_id             UUID NOT NULL UNIQUE REFERENCES users(id) ON DELETE CASCADE,
    -- BVN (11 digits) — stored encrypted in production
    bvn                 TEXT,
    bvn_verified        BOOLEAN NOT NULL DEFAULT false,
    -- NIN (11 digits) — stored encrypted in production
    nin                 TEXT,
    nin_verified        BOOLEAN NOT NULL DEFAULT false,
    document_type       document_type,
    document_url        TEXT,
    document_status     kyc_document_status NOT NULL DEFAULT 'not_submitted',
    -- Face-match liveness score (0–100)
    liveness_score      SMALLINT,
    reviewer_id         UUID REFERENCES users(id),
    rejection_reason    TEXT,
    submitted_at        TIMESTAMPTZ,
    verified_at         TIMESTAMPTZ,
    created_at          TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at          TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX idx_kyc_user_id         ON kyc_records (user_id);
CREATE INDEX idx_kyc_document_status ON kyc_records (document_status);
