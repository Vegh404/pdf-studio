-- Statistik dan daftar job untuk dashboard admin dibaca menurut waktu.
CREATE INDEX jobs_created_idx ON processing_jobs (created_at DESC);
