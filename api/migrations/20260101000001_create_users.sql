-- ─────────────────────────────────────────────────────────────────────────────
-- Shappay — Migration 001: Users
-- ─────────────────────────────────────────────────────────────────────────────

CREATE TYPE user_role AS ENUM ('customer', 'merchant', 'admin', 'superadmin');
CREATE TYPE user_status AS ENUM ('active', 'suspended', 'deactivated', 'pending_verification');
CREATE TYPE kyc_level AS ENUM ('tier1', 'tier2', 'tier3');

CREATE TABLE users (
    id              UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    email           TEXT NOT NULL UNIQUE,
    phone           TEXT NOT NULL UNIQUE,
    first_name      TEXT NOT NULL,
    last_name       TEXT NOT NULL,
    password_hash   TEXT NOT NULL,
    -- AES-256-GCM encrypted PIN (hex(nonce):hex(ciphertext))
    pin_hash        TEXT,
    role            user_role   NOT NULL DEFAULT 'customer',
    status          user_status NOT NULL DEFAULT 'pending_verification',
    -- TOTP 2FA
    totp_secret     TEXT,
    totp_enabled    BOOLEAN NOT NULL DEFAULT false,
    -- CBN KYC tier
    kyc_level       kyc_level NOT NULL DEFAULT 'tier1',
    created_at      TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at      TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX idx_users_email   ON users (email);
CREATE INDEX idx_users_phone   ON users (phone);
CREATE INDEX idx_users_status  ON users (status);
CREATE INDEX idx_users_role    ON users (role);
