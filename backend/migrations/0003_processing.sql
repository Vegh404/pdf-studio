-- Pilihan pengguna untuk satu proses: nomor halaman, urutan file, atau preset.
ALTER TABLE job_tasks ADD COLUMN options jsonb NOT NULL DEFAULT '{}'::jsonb;

-- Satu job hanya boleh punya satu proses yang belum selesai.
CREATE UNIQUE INDEX tasks_one_active_per_job ON job_tasks (job_id)
    WHERE status IN ('queued', 'running');
