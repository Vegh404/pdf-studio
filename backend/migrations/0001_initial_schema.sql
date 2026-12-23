-- Hanya metadata operasional. Isi dokumen, token mentah, dan password PDF
-- tidak boleh disimpan di database.

CREATE TABLE admin_users (
    id            uuid PRIMARY KEY DEFAULT gen_random_uuid(),
    username      text NOT NULL CHECK (length(username) BETWEEN 3 AND 254),
    password_hash text NOT NULL,
    role          text NOT NULL DEFAULT 'admin' CHECK (role IN ('admin', 'viewer')),
    is_active     boolean NOT NULL DEFAULT true,
    created_at    timestamptz NOT NULL DEFAULT now(),
    updated_at    timestamptz NOT NULL DEFAULT now(),
    last_login_at timestamptz
);
CREATE UNIQUE INDEX admin_users_username_key ON admin_users (lower(username));

CREATE TABLE admin_sessions (
    id            uuid PRIMARY KEY DEFAULT gen_random_uuid(),
    admin_user_id uuid NOT NULL REFERENCES admin_users (id) ON DELETE CASCADE,
    token_hash    bytea NOT NULL UNIQUE CHECK (octet_length(token_hash) = 32),
    created_at    timestamptz NOT NULL DEFAULT now(),
    expires_at    timestamptz NOT NULL,
    revoked_at    timestamptz,
    CHECK (expires_at > created_at)
);
CREATE INDEX admin_sessions_user_idx ON admin_sessions (admin_user_id);
CREATE INDEX admin_sessions_expiry_idx ON admin_sessions (expires_at);

CREATE TABLE processing_jobs (
    id                      uuid PRIMARY KEY DEFAULT gen_random_uuid(),
    -- SHA-256 dari token. Dikosongkan setelah job selesai dibersihkan.
    access_token_hash       bytea CHECK (octet_length(access_token_hash) = 32),
    tool_type               text NOT NULL,
    status                  text NOT NULL DEFAULT 'created' CHECK (status IN (
                                'created', 'uploading', 'queued', 'processing', 'completed',
                                'failed', 'expired', 'cleaning', 'cleaned', 'cancelled')),
    created_at              timestamptz NOT NULL DEFAULT now(),
    first_upload_at         timestamptz,
    expires_at              timestamptz,
    -- Batas untuk job yang tidak pernah menerima upload.
    abandon_at              timestamptz NOT NULL DEFAULT now() + interval '30 minutes',
    started_at              timestamptz,
    completed_at            timestamptz,
    cleanup_status          text NOT NULL DEFAULT 'pending' CHECK (cleanup_status IN (
                                'pending', 'running', 'retry', 'done')),
    cleanup_attempts        integer NOT NULL DEFAULT 0 CHECK (cleanup_attempts >= 0),
    cleanup_next_attempt_at timestamptz,
    cleanup_last_error      text,
    error_code              text,
    error_message           text,
    metadata                jsonb NOT NULL DEFAULT '{}'::jsonb,
    CONSTRAINT jobs_expiry_set_together
        CHECK ((first_upload_at IS NULL) = (expires_at IS NULL)),
    CONSTRAINT jobs_retention_max_30_minutes
        CHECK (expires_at > first_upload_at
               AND expires_at <= first_upload_at + interval '30 minutes'),
    CONSTRAINT jobs_token_until_cleaned
        CHECK (status = 'cleaned' OR access_token_hash IS NOT NULL),
    -- Target foreign key gabungan dari job_files.
    CONSTRAINT jobs_id_expiry_key UNIQUE (id, expires_at)
);
CREATE INDEX jobs_expiry_idx ON processing_jobs (expires_at) WHERE status <> 'cleaned';
CREATE INDEX jobs_abandon_idx ON processing_jobs (abandon_at)
    WHERE expires_at IS NULL AND status <> 'cleaned';
CREATE INDEX jobs_status_created_idx ON processing_jobs (status, created_at DESC);
CREATE INDEX jobs_tool_created_idx ON processing_jobs (tool_type, created_at DESC);

-- Expiry ditetapkan sekali saat upload pertama dan tidak pernah berubah.
CREATE FUNCTION reject_expiry_change() RETURNS trigger LANGUAGE plpgsql AS $$
BEGIN
    IF (OLD.expires_at IS NOT NULL AND NEW.expires_at IS DISTINCT FROM OLD.expires_at)
       OR (OLD.first_upload_at IS NOT NULL
           AND NEW.first_upload_at IS DISTINCT FROM OLD.first_upload_at) THEN
        RAISE EXCEPTION 'job expiry is immutable' USING ERRCODE = 'check_violation';
    END IF;
    RETURN NEW;
END;
$$;
CREATE TRIGGER jobs_expiry_immutable
    BEFORE UPDATE ON processing_jobs
    FOR EACH ROW EXECUTE FUNCTION reject_expiry_change();

CREATE TABLE job_tasks (
    id          uuid PRIMARY KEY DEFAULT gen_random_uuid(),
    job_id      uuid NOT NULL REFERENCES processing_jobs (id) ON DELETE CASCADE,
    kind        text NOT NULL CHECK (kind IN ('inspect', 'process', 'archive')),
    status      text NOT NULL DEFAULT 'queued' CHECK (status IN (
                    'queued', 'running', 'succeeded', 'failed', 'cancelled')),
    progress    smallint NOT NULL DEFAULT 0 CHECK (progress BETWEEN 0 AND 100),
    attempt     integer NOT NULL DEFAULT 0 CHECK (attempt >= 0),
    worker_id   text,
    lease_until timestamptz,
    created_at  timestamptz NOT NULL DEFAULT now(),
    finished_at timestamptz,
    CHECK (status <> 'running' OR (worker_id IS NOT NULL AND lease_until IS NOT NULL))
);
CREATE INDEX tasks_queue_idx ON job_tasks (created_at) WHERE status = 'queued';
CREATE INDEX tasks_lease_idx ON job_tasks (lease_until) WHERE status = 'running';
CREATE INDEX tasks_job_idx ON job_tasks (job_id);

CREATE TABLE job_files (
    id            uuid PRIMARY KEY DEFAULT gen_random_uuid(),
    job_id        uuid NOT NULL,
    original_name text NOT NULL CHECK (length(original_name) BETWEEN 1 AND 255),
    internal_name text NOT NULL,
    relative_path text NOT NULL,
    mime_type     text NOT NULL,
    size_bytes    bigint NOT NULL CHECK (size_bytes >= 0),
    page_count    integer CHECK (page_count >= 0),
    sort_order    integer NOT NULL DEFAULT 0,
    file_role     text NOT NULL CHECK (file_role IN (
                      'input', 'output', 'intermediate', 'thumbnail', 'archive')),
    status        text NOT NULL DEFAULT 'received' CHECK (status IN (
                      'received', 'ready', 'rejected', 'deleted')),
    created_at    timestamptz NOT NULL DEFAULT now(),
    expires_at    timestamptz NOT NULL,
    UNIQUE (job_id, relative_path),
    -- Menjamin setiap file memiliki expiry yang sama persis dengan job induk.
    CONSTRAINT files_inherit_job_expiry FOREIGN KEY (job_id, expires_at)
        REFERENCES processing_jobs (id, expires_at) ON DELETE CASCADE
);
CREATE INDEX files_job_role_idx ON job_files (job_id, file_role);

CREATE TABLE processing_events (
    id         bigint GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    job_id     uuid NOT NULL REFERENCES processing_jobs (id) ON DELETE CASCADE,
    event_type text NOT NULL,
    message    text NOT NULL,
    metadata   jsonb NOT NULL DEFAULT '{}'::jsonb,
    created_at timestamptz NOT NULL DEFAULT now()
);
CREATE INDEX events_job_created_idx ON processing_events (job_id, created_at);

CREATE TABLE system_settings (
    key        text PRIMARY KEY,
    value      jsonb NOT NULL,
    updated_at timestamptz NOT NULL DEFAULT now(),
    updated_by uuid REFERENCES admin_users (id) ON DELETE SET NULL
);

CREATE TABLE admin_activity_logs (
    id            bigint GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    admin_user_id uuid REFERENCES admin_users (id) ON DELETE SET NULL,
    action        text NOT NULL,
    target_type   text,
    target_id     text,
    metadata      jsonb NOT NULL DEFAULT '{}'::jsonb,
    created_at    timestamptz NOT NULL DEFAULT now()
);
CREATE INDEX admin_activity_created_idx ON admin_activity_logs (created_at DESC);
