-- Ringkasan hasil OCR: nomor halaman dan tingkat keyakinan, tanpa isi dokumen.
ALTER TABLE job_tasks ADD COLUMN report jsonb;

-- Bahasa OCR yang terpasang di worker, supaya API tidak perlu mengakses Tesseract.
ALTER TABLE worker_heartbeats ADD COLUMN ocr_languages text[] NOT NULL DEFAULT '{}';
