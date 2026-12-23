-- Bahasa untuk nama file hasil.
ALTER TABLE job_tasks ADD COLUMN language text NOT NULL DEFAULT 'id'
    CHECK (language IN ('id', 'en'));

-- Angka di dalam pesan error (batas, urutan file), supaya klien bisa menerjemahkannya.
ALTER TABLE processing_jobs ADD COLUMN error_params jsonb;
