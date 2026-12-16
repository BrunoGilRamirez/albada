-- Add durable desktop-delivery timing and missed-history review state.
-- Existing notification rows and identifiers are preserved.
ALTER TABLE notification_deliveries ADD COLUMN reviewed_at TEXT;
ALTER TABLE notification_deliveries ADD COLUMN desktop_claimed_at TEXT;
ALTER TABLE notification_deliveries ADD COLUMN relevance_until TEXT;
ALTER TABLE notification_deliveries ADD COLUMN event_kind TEXT;

CREATE INDEX idx_notification_deliveries_missed_unreviewed
ON notification_deliveries (workspace_id, scheduled_at, id)
WHERE status = 'missed' AND reviewed_at IS NULL;
