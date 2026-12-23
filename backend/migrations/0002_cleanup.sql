-- Hasil akhir job disimpan terpisah karena status akan menjadi 'cleaned'.
ALTER TABLE processing_jobs
    ADD COLUMN outcome text CHECK (outcome IN ('completed', 'failed', 'cancelled', 'expired')),
    ADD COLUMN cleaned_at timestamptz,
    -- Selesai berarti tidak ada lagi token yang bisa membuka job ini.
    ADD CONSTRAINT jobs_cleaned_is_final CHECK (
        status <> 'cleaned'
        OR (cleaned_at IS NOT NULL AND access_token_hash IS NULL AND cleanup_status = 'done'));

UPDATE processing_jobs SET outcome = 'cancelled' WHERE status = 'cancelled';

CREATE INDEX jobs_cleanup_idx ON processing_jobs (cleanup_next_attempt_at)
    WHERE status IN ('expired', 'cancelled', 'cleaning');
CREATE INDEX jobs_cleaned_idx ON processing_jobs (cleaned_at) WHERE status = 'cleaned';

CREATE TABLE worker_heartbeats (
    worker_id       text PRIMARY KEY,
    kind            text NOT NULL,
    started_at      timestamptz NOT NULL DEFAULT now(),
    last_seen_at    timestamptz NOT NULL DEFAULT now(),
    -- Terakhir kali satu putaran selesai tanpa error.
    last_success_at timestamptz
);
CREATE INDEX heartbeats_kind_idx ON worker_heartbeats (kind, last_success_at DESC);
