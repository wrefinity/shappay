-- ─────────────────────────────────────────────────────────────────────────────
-- Shappay — Migration 008: Notifications
-- ─────────────────────────────────────────────────────────────────────────────

CREATE TYPE notification_type AS ENUM (
    'transaction_success',
    'transaction_failed',
    'transaction_reversed',
    'qr_scanned',
    'kyc_approved',
    'kyc_rejected',
    'security_alert',
    'system_announcement'
);

CREATE TYPE notification_channel AS ENUM ('push', 'email', 'sms', 'in_app');

CREATE TABLE notifications (
    id                  UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    user_id             UUID NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    notification_type   notification_type NOT NULL,
    channel             notification_channel NOT NULL,
    title               TEXT NOT NULL,
    body                TEXT NOT NULL,
    metadata            JSONB,
    is_read             BOOLEAN NOT NULL DEFAULT false,
    read_at             TIMESTAMPTZ,
    created_at          TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX idx_notifications_user_id    ON notifications (user_id);
CREATE INDEX idx_notifications_unread     ON notifications (user_id, is_read) WHERE is_read = false;
CREATE INDEX idx_notifications_created_at ON notifications (created_at DESC);
