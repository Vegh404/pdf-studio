//! Memperbaiki, mengunci, dan membuka kunci PDF dengan mesin asli.

#![allow(clippy::unwrap_used)]

mod common;

use common::{A4, Lab, labels, numbered, pdf};
use pdf_studio_core::models::{Job, OcrReport};
use serde_json::{Value, json};
use sqlx::{PgPool, types::Json};

/// Menjalankan qpdf langsung, di luar aplikasi.
fn qpdf(lab: &Lab, options: &[&str], input: &[u8]) -> (Option<i32>, Vec<u8>) {
    let (from, to) = (lab.root.join("dari.pdf"), lab.root.join("ke.pdf"));
    std::fs::write(&from, input).unwrap();
    let _ = std::fs::remove_file(&to);
    let status = std::process::Command::new(&lab.config.qpdf_path)
        .args(options)
        .args([&from, &to])
        .status()
        .unwrap();
    (status.code(), std::fs::read(&to).unwrap_or_default())
}

/// Bentuk yang ditulis program modern: hampir semua objek terkompresi.
fn compact(lab: &Lab, input: &[u8]) -> Vec<u8> {
    let (code, bytes) = qpdf(lab, &["--object-streams=generate"], input);
    assert_eq!(code, Some(0));
    bytes
}

async fn empty_pages(lab: &Lab, job: &Job) -> Vec<u32> {
    let report: Json<OcrReport> =
        sqlx::query_scalar("SELECT report FROM job_tasks WHERE job_id = $1")
            .bind(job.id)
            .fetch_one(&lab.pool)
            .await
            .unwrap();
    report.0.empty
}

/// Semua file milik job, di folder mana pun.
fn stored_bytes(folder: &std::path::Path) -> Vec<Vec<u8>> {
    std::fs::read_dir(folder)
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .flat_map(|path| {
            if path.is_dir() {
                stored_bytes(&path)
            } else {
                vec![std::fs::read(path).unwrap()]
            }
        })
        .collect()
}

fn without_tail(bytes: &[u8]) -> &[u8] {
    let at = bytes
        .windows(9)
        .rposition(|window| window == b"startxref")
        .unwrap();
    &bytes[..at]
}

#[sqlx::test(migrations = "../../migrations")]
async fn damaged_documents_are_repaired(pool: PgPool) {
    let lab = Lab::new(pool, &[]).await;
    let plain = numbered("A", 6);
    let packed = compact(&lab, &plain);
    let wrong_index = String::from_utf8_lossy(&plain).replace("startxref\n", "startxref\n9");
    for (name, damaged) in [
        ("tanpa penutup", without_tail(&plain).to_vec()),
        ("daftar isi salah", wrong_index.into_bytes()),
        ("terkompresi tanpa penutup", without_tail(&packed).to_vec()),
        ("tidak rusak", plain.clone()),
    ] {
        let (job, _) = lab.job("repair", &[("skripsi.pdf", &damaged)]).await;
        let results = lab.process(&job, json!({"tool": "repair"})).await;
        assert_eq!(labels(&results[0].1), labels(&plain), "{name}");
        assert_eq!(results[0].0.original_name, "skripsi-diperbaiki.pdf");
        assert_eq!(empty_pages(&lab, &job).await, [0_u32; 0], "{name}");
        assert_eq!(qpdf(&lab, &[], &results[0].1).0, Some(0), "{name}");
    }
}

#[sqlx::test(migrations = "../../migrations")]
async fn cut_off_downloads_keep_what_arrived(pool: PgPool) {
    let lab = Lab::new(pool, &[]).await;
    let plain = numbered("B", 40);
    let cut = &plain[..plain.len() / 2];
    let (job, _) = lab.job("repair", &[("unduhan.pdf", cut)]).await;
    let results = lab.process(&job, json!({"tool": "repair"})).await;
    let pages = results[0].0.page_count.unwrap();
    // Halaman yang isinya tidak ikut terunduh harus diakui, bukan dianggap pulih.
    let empty = empty_pages(&lab, &job).await.len() as i32;
    assert!(pages - empty >= 10 && pages <= 40, "{pages} {empty}");
}

#[sqlx::test(migrations = "../../migrations")]
async fn hopeless_and_locked_documents_are_refused(pool: PgPool) {
    let lab = Lab::new(pool, &[]).await;
    let repair = || json!({"tool": "repair"});
    let blank = pdf(&[(" ", A4)], None);
    let junk = [&b"%PDF-1.7\n"[..], &[7; 5000]].concat();
    for damaged in [&junk[..], b"%PDF-1.7\n", &blank] {
        let (job, _) = lab.job("repair", &[("a.pdf", damaged)]).await;
        assert_eq!(lab.failure(&job, repair()).await.0, "BEYOND_REPAIR");
    }
    let options = ["--encrypt", "buka", "atur", "256", "--"];
    let locked = qpdf(&lab, &options, &numbered("A", 1)).1;
    let (job, _) = lab.job("repair", &[("a.pdf", &locked)]).await;
    assert_eq!(lab.failure(&job, repair()).await.0, "PASSWORD_PROTECTED");
    // Setelah terpotong, enkripsinya tidak boleh membuat isi acak dianggap berhasil.
    let (job, _) = lab.job("repair", &[("a.pdf", without_tail(&locked))]).await;
    let code = lab.failure(&job, repair()).await.0;
    assert!(
        ["PASSWORD_PROTECTED", "BEYOND_REPAIR"].contains(&code.as_str()),
        "{code}"
    );
}

#[sqlx::test(migrations = "../../migrations")]
async fn passwords_lock_and_unlock(pool: PgPool) {
    let lab = Lab::new(pool, &[]).await;
    let plain = numbered("A", 3);
    let options = |tool: &str, password: &str| json!({"tool": tool, "password": password});
    for password in [
        "rahasia",
        "--decrypt",
        "kucing & \"anjing\" ñ 猫",
        " @spasi ",
    ] {
        let (job, _) = lab.job("lock", &[("gaji.pdf", &plain)]).await;
        let locked = lab.process(&job, options("lock", password)).await;
        assert_eq!(locked[0].0.original_name, "gaji-terkunci.pdf");
        assert_eq!(locked[0].0.page_count, Some(3));
        assert_ne!(qpdf(&lab, &[], &locked[0].1).0, Some(0));

        let (job, _) = lab.job("unlock", &[("gaji.pdf", &locked[0].1)]).await;
        let failure = lab.failure(&job, options("unlock", "salah")).await;
        assert_eq!(failure.0, "WRONG_DOCUMENT_PASSWORD");
        assert_eq!(stored_bytes(&lab.root.join(job.id.to_string())).len(), 1);
        // Boleh dicoba lagi tanpa mengunggah ulang.
        let opened = lab.process(&job, options("unlock", password)).await;
        assert_eq!(labels(&opened[0].1), labels(&plain));
        assert_eq!(qpdf(&lab, &[], &opened[0].1).0, Some(0));
    }

    let (job, _) = lab.job("lock", &[("a.pdf", &plain)]).await;
    lab.process(&job, options("lock", "S4ngatRahasia")).await;
    // Tersisa file asli dan hasilnya saja.
    let files = stored_bytes(&lab.root.join(job.id.to_string()));
    assert_eq!(files.len(), 2);
    assert!(files.iter().all(|bytes| bytes.starts_with(b"%PDF")));
    let stored: Vec<Value> = sqlx::query_scalar(
        "SELECT to_jsonb(t) FROM job_tasks t UNION ALL SELECT to_jsonb(f) FROM job_files f
         UNION ALL SELECT to_jsonb(j) FROM processing_jobs j
         UNION ALL SELECT to_jsonb(e) FROM processing_events e",
    )
    .fetch_all(&lab.pool)
    .await
    .unwrap();
    assert!(!stored.is_empty());
    assert!(!Value::from(stored).to_string().contains("S4ngatRahasia"));
}

#[sqlx::test(migrations = "../../migrations")]
async fn restrictions_need_the_password_too(pool: PgPool) {
    let lab = Lab::new(pool, &[]).await;
    let plain = numbered("A", 1);
    let rules = ["--encrypt", "", "pemilik", "256", "--print=none", "--"];
    let restricted = qpdf(&lab, &rules, &plain).1;
    let (job, _) = lab.job("unlock", &[("a.pdf", &restricted)]).await;
    let unlock = |password| json!({"tool": "unlock", "password": password});
    let failure = lab.failure(&job, unlock("tebakan")).await;
    assert_eq!(failure.0, "WRONG_DOCUMENT_PASSWORD");
    let opened = lab.process(&job, unlock("pemilik")).await;
    assert_eq!(labels(&opened[0].1), labels(&plain));

    for (content, code) in [
        (&plain[..], "NOT_ENCRYPTED"),
        (b"%PDF-1.7\nrusak", "CORRUPT_FILE"),
    ] {
        let (job, _) = lab.job("unlock", &[("a.pdf", content)]).await;
        assert_eq!(lab.failure(&job, unlock("x")).await.0, code);
    }
}
