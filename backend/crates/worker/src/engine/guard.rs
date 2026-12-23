//! Batas sumber daya untuk proses yang membuka dokumen dari pengguna.
//!
//! Dokumen beberapa megabyte bisa mengembang menjadi belasan gigabyte di memori, jadi batas waktu
//! saja tidak cukup untuk melindungi server.

use std::time::Duration;

use sysinfo::{Pid, ProcessRefreshKind, ProcessesToUpdate, System};

const MEMORY_CHECK_EVERY: Duration = Duration::from_millis(200);

/// Selesai hanya jika proses itu memakai memori lebih dari `max_bytes`.
pub async fn memory_exceeded(pid: Option<u32>, max_bytes: u64) {
    let Some(pid) = pid.map(Pid::from_u32) else {
        return std::future::pending().await;
    };
    let Ok(mut system) = System::new() else {
        tracing::error!(alert = "engine_memory_unwatched");
        return std::future::pending().await;
    };
    loop {
        tokio::time::sleep(MEMORY_CHECK_EVERY).await;
        system.refresh_processes_specifics(
            ProcessesToUpdate::Some(&[pid]),
            true,
            ProcessRefreshKind::nothing().with_memory(),
        );
        if let Some(process) = system.process(pid)
            && used(process) > max_bytes
        {
            tracing::warn!("engine stopped: memory limit reached");
            return;
        }
    }
}

fn used(process: &sysinfo::Process) -> u64 {
    // Di Windows nilai ini adalah memori yang dipesan, termasuk yang sudah dipindah ke disk. Di
    // Linux isinya ruang alamat, yang jauh lebih besar dari pemakaian sebenarnya.
    if cfg!(windows) {
        process.memory().max(process.virtual_memory())
    } else {
        process.memory()
    }
}

/// Batas dari kernel, untuk lonjakan yang lebih cepat dari pemeriksaan berkala.
#[cfg(target_os = "linux")]
pub fn restrict(pid: u32, max_memory: u64, max_file: u64) {
    use rustix::process::{Pid, Resource, Rlimit, prlimit, setpriority_process};

    let Some(pid) = i32::try_from(pid).ok().and_then(Pid::from_raw) else {
        return;
    };
    let limit = |value| Rlimit {
        current: Some(value),
        maximum: Some(value),
    };
    let limits = [
        // Sedikit di atas batas utama, supaya biasanya penyebabnya masih bisa dilaporkan.
        (Resource::Data, max_memory + max_memory / 4),
        (Resource::Fsize, max_file),
        // Core dump memuat isi dokumen.
        (Resource::Core, 0),
    ];
    for (resource, value) in limits {
        // Proses yang sudah selesai tidak perlu dibatasi lagi.
        if prlimit(Some(pid), resource, limit(value)).is_err() {
            tracing::debug!("engine limit not applied");
        }
    }
    // API harus tetap responsif saat engine memakai semua CPU.
    let _ = setpriority_process(Some(pid), 10);
}

#[cfg(not(target_os = "linux"))]
pub fn restrict(_pid: u32, _max_memory: u64, _max_file: u64) {}
