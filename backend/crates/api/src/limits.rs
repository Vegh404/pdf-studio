//! Batas pemakaian per pengunjung. Alamat IP hanya dipakai di memori, tidak dicatat atau disimpan.

use std::{
    collections::HashMap,
    net::{IpAddr, Ipv4Addr, Ipv6Addr, SocketAddr},
    sync::{Mutex, MutexGuard, PoisonError},
    time::{Duration, Instant},
};

use axum::{
    extract::{ConnectInfo, FromRequestParts, Request, State},
    http::{Extensions, HeaderMap, Method, request::Parts},
    middleware::Next,
    response::{IntoResponse, Response},
};
use pdf_studio_core::{
    config::Config, errors::AppError, network::AddressRange, repositories::tasks,
};
use sqlx::PgPool;
use uuid::Uuid;

use crate::{AppState, errors::ApiError};

/// Unggahan punya batas waktunya sendiri. Batas ini mencegah koneksi yang sengaja digantung.
const REQUEST_TIMEOUT: Duration = Duration::from_secs(60);
const TEN_MINUTES: Duration = Duration::from_secs(600);
const HALF_DAY: Duration = Duration::from_secs(12 * 3600);
const JOB_MEMORY: Duration = Duration::from_secs(1800);
const UPLOAD_RETRY_SECS: u64 = 5;

fn lock<T>(value: &Mutex<T>) -> MutexGuard<'_, T> {
    value.lock().unwrap_or_else(PoisonError::into_inner)
}

/// Pengirim request. Satu jaringan IPv6 /64 dihitung sebagai satu pengunjung, karena satu
/// pelanggan internet menguasai semua alamat di dalamnya.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Client(pub IpAddr);

impl Client {
    const UNKNOWN: Self = Self(IpAddr::V4(Ipv4Addr::UNSPECIFIED));

    fn new(address: IpAddr) -> Self {
        Self(match address.to_canonical() {
            IpAddr::V6(v6) => Ipv6Addr::from_bits(v6.to_bits() & (u128::MAX << 64)).into(),
            v4 => v4,
        })
    }

    /// `X-Forwarded-For` hanya dibaca jika dikirim proxy tepercaya, dari kanan ke kiri. Bagian
    /// kirinya bisa diisi siapa saja.
    fn identify(peer: IpAddr, headers: &HeaderMap, trusted: &[AddressRange]) -> Self {
        let is_trusted = |address: IpAddr| trusted.iter().any(|range| range.contains(address));
        let mut address = peer;
        let hops: Vec<&str> = headers
            .get_all("x-forwarded-for")
            .iter()
            .filter_map(|value| value.to_str().ok())
            .flat_map(|value| value.split(','))
            .collect();
        for hop in hops.into_iter().rev() {
            if !is_trusted(address) {
                break;
            }
            let Ok(previous) = hop.trim().parse() else {
                break;
            };
            address = previous;
        }
        Self::new(address)
    }

    fn of(extensions: &Extensions) -> Self {
        extensions.get().copied().unwrap_or(Self::UNKNOWN)
    }
}

impl<S: Sync> FromRequestParts<S> for Client {
    type Rejection = std::convert::Infallible;

    async fn from_request_parts(parts: &mut Parts, _: &S) -> Result<Self, Self::Rejection> {
        Ok(Self::of(&parts.extensions))
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Action {
    Request,
    CreateJob,
    Upload,
    /// Dihitung dalam byte.
    UploadBytes,
    Process,
    Login,
    /// Pertanyaan yang dijawab AI.
    Chat,
}

#[derive(Debug, Clone, Copy)]
struct Bucket {
    tokens: f64,
    updated: Instant,
}

/// Token bucket: jatah penuh di awal, lalu terisi kembali sedikit demi sedikit.
#[derive(Debug, Default)]
struct Buckets {
    entries: HashMap<(Action, Client), Bucket>,
    prune_at: usize,
}

pub struct Limiter {
    requests_per_minute: u32,
    upload_quota: u64,
    trusted_proxies: Vec<AddressRange>,
    uploads_per_client: usize,
    jobs_per_client: u32,
    buckets: Mutex<Buckets>,
    uploading: Mutex<HashMap<Client, usize>>,
    jobs: Mutex<HashMap<Client, Vec<StartedJob>>>,
}

impl Limiter {
    pub fn new(config: &Config) -> Self {
        Self {
            requests_per_minute: config.requests_per_minute,
            upload_quota: config.upload_quota_bytes,
            trusted_proxies: config.trusted_proxies.clone(),
            // Satu pengunjung tidak boleh menahan semua slot unggahan.
            uploads_per_client: (config.max_concurrent_uploads / 2).max(1),
            jobs_per_client: config.max_active_jobs_per_client,
            buckets: Mutex::default(),
            uploading: Mutex::default(),
            jobs: Mutex::default(),
        }
    }

    /// Jatah penuh, dan waktu untuk mengisinya dari kosong.
    fn budget(&self, action: Action) -> (f64, Duration) {
        match action {
            Action::Request => (f64::from(self.requests_per_minute), Duration::from_secs(60)),
            Action::CreateJob | Action::Process => (60.0, TEN_MINUTES),
            Action::Upload => (200.0, TEN_MINUTES),
            Action::UploadBytes => (self.upload_quota as f64, JOB_MEMORY),
            Action::Login => (30.0, TEN_MINUTES / 2),
            Action::Chat => (20.0, HALF_DAY),
        }
    }

    /// Mengambil satu jatah.
    pub fn take(&self, action: Action, client: Client) -> Result<(), AppError> {
        self.spend(action, client, 1.0, 1.0, Instant::now())
    }

    /// Menolak jika kuota byte sudah habis, tanpa mengurangi apa pun.
    pub fn check_upload_quota(&self, client: Client) -> Result<(), AppError> {
        self.spend(Action::UploadBytes, client, 1.0, 0.0, Instant::now())
    }

    /// Ukuran unggahan baru diketahui sesudahnya, jadi saldo boleh menjadi negatif.
    pub fn charge_upload(&self, client: Client, bytes: u64) {
        let now = Instant::now();
        let _ = self.spend(Action::UploadBytes, client, f64::MIN, bytes as f64, now);
    }

    fn spend(
        &self,
        action: Action,
        client: Client,
        needed: f64,
        cost: f64,
        now: Instant,
    ) -> Result<(), AppError> {
        let (capacity, refill) = self.budget(action);
        let per_second = capacity / refill.as_secs_f64();
        let mut buckets = lock(&self.buckets);
        if buckets.entries.len() >= buckets.prune_at {
            // Jatah yang sudah penuh kembali sama artinya dengan belum pernah tercatat.
            buckets.entries.retain(|(action, _), bucket| {
                now.saturating_duration_since(bucket.updated) < self.budget(*action).1 * 2
            });
            buckets.prune_at = (buckets.entries.len() * 2).max(1024);
        }
        let bucket = buckets.entries.entry((action, client)).or_insert(Bucket {
            tokens: capacity,
            updated: now,
        });
        let elapsed = now.saturating_duration_since(bucket.updated).as_secs_f64();
        bucket.tokens = (bucket.tokens + elapsed * per_second).min(capacity);
        bucket.updated = now;
        if bucket.tokens < needed {
            let wait = ((needed - bucket.tokens) / per_second).ceil().max(1.0);
            return Err(AppError::RateLimited {
                retry_after: wait as u64,
            });
        }
        bucket.tokens -= cost;
        Ok(())
    }

    /// Slot unggahan milik satu pengunjung, dilepas saat nilainya dibuang.
    pub fn upload_slot(&self, client: Client) -> Result<UploadSlot<'_>, AppError> {
        let mut uploading = lock(&self.uploading);
        let used = uploading.entry(client).or_default();
        if *used >= self.uploads_per_client {
            return Err(AppError::RateLimited {
                retry_after: UPLOAD_RETRY_SECS,
            });
        }
        *used += 1;
        Ok(UploadSlot {
            limiter: self,
            client,
        })
    }

    /// Memastikan pengunjung belum punya terlalu banyak dokumen di antrean. Database tidak
    /// menyimpan alamat, jadi daftar jobnya dipegang di sini.
    pub async fn reserve_job(
        &self,
        pool: &PgPool,
        client: Client,
        job_id: Uuid,
    ) -> Result<JobReservation<'_>, AppError> {
        let (reservation, others, reserved) = self.note_job(client, job_id, Instant::now());
        let active = tasks::active_jobs(pool, &others).await?;
        if active.len() + reserved >= self.jobs_per_client as usize {
            return Err(AppError::TooManyActive {
                max: self.jobs_per_client,
            });
        }
        Ok(reservation)
    }

    /// Pemesanan dicatat sebelum database dibaca, supaya permintaan bersamaan tidak lolos.
    fn note_job(
        &self,
        client: Client,
        job_id: Uuid,
        now: Instant,
    ) -> (JobReservation<'_>, Vec<Uuid>, usize) {
        let mut jobs = lock(&self.jobs);
        jobs.retain(|_, started| {
            started.retain(|job| now.saturating_duration_since(job.at) < JOB_MEMORY);
            !started.is_empty()
        });
        let started = jobs.entry(client).or_default();
        let others: Vec<_> = started
            .iter()
            .filter(|job| !job.reserved && job.id != job_id)
            .map(|job| job.id)
            .collect();
        let reserved = started
            .iter()
            .filter(|job| job.reserved && job.id != job_id)
            .count();
        let ticket = Uuid::new_v4();
        started.push(StartedJob {
            id: job_id,
            ticket,
            reserved: true,
            at: now,
        });
        let reservation = JobReservation {
            limiter: self,
            client,
            ticket,
            started: false,
        };
        (reservation, others, reserved)
    }
}

struct StartedJob {
    id: Uuid,
    ticket: Uuid,
    /// Permintaannya sedang diproses dan belum tentu berhasil masuk antrean.
    reserved: bool,
    at: Instant,
}

pub struct UploadSlot<'a> {
    limiter: &'a Limiter,
    client: Client,
}

impl Drop for UploadSlot<'_> {
    fn drop(&mut self) {
        let mut uploading = lock(&self.limiter.uploading);
        if let Some(used) = uploading.get_mut(&self.client) {
            *used -= 1;
            if *used == 0 {
                uploading.remove(&self.client);
            }
        }
    }
}

/// Dibatalkan saat dibuang, kecuali `started` dipanggil.
pub struct JobReservation<'a> {
    limiter: &'a Limiter,
    client: Client,
    ticket: Uuid,
    started: bool,
}

impl JobReservation<'_> {
    pub fn started(mut self) {
        self.started = true;
    }
}

impl Drop for JobReservation<'_> {
    fn drop(&mut self) {
        let mut jobs = lock(&self.limiter.jobs);
        let Some(started) = jobs.get_mut(&self.client) else {
            return;
        };
        if self.started {
            for job in started.iter_mut().filter(|job| job.ticket == self.ticket) {
                job.reserved = false;
            }
        } else {
            started.retain(|job| job.ticket != self.ticket);
        }
    }
}

/// Mengenali pengunjung, membatasi jumlah requestnya, dan memutus request yang menggantung.
pub async fn guard(State(state): State<AppState>, mut request: Request, next: Next) -> Response {
    let peer = request
        .extensions()
        .get::<ConnectInfo<SocketAddr>>()
        .map_or(Client::UNKNOWN.0, |ConnectInfo(address)| address.ip());
    let limiter = &state.limiter;
    let client = Client::identify(peer, request.headers(), &limiter.trusted_proxies);
    if let Err(error) = limiter.take(Action::Request, client) {
        return ApiError(error).into_response();
    }
    request.extensions_mut().insert(client);
    let path = request.uri().path();
    let upload =
        request.method() == Method::POST && (path.ends_with("/files") || path.ends_with("/images"));
    if upload {
        return next.run(request).await;
    }
    tokio::time::timeout(REQUEST_TIMEOUT, next.run(request))
        .await
        .unwrap_or_else(|_| ApiError(AppError::UploadTimeout).into_response())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn limiter() -> Limiter {
        let config = Config::from_lookup(|key| match key {
            "DATABASE_URL" => Some("postgres://unused".into()),
            "STORAGE_ROOT" if cfg!(windows) => Some("C:/data/jobs".into()),
            "STORAGE_ROOT" => Some("/data/jobs".into()),
            "UPLOAD_QUOTA_MB" => Some("200".into()),
            _ => None,
        });
        Limiter::new(&config.unwrap())
    }

    fn client(last: u8) -> Client {
        Client::new(IpAddr::from([203, 0, 113, last]))
    }

    fn identified(peer: &str, forwarded: &[&str]) -> String {
        let trusted = ["127.0.0.1".parse().unwrap(), "10.0.0.0/8".parse().unwrap()];
        let mut headers = HeaderMap::new();
        for value in forwarded {
            headers.append("x-forwarded-for", value.parse().unwrap());
        }
        Client::identify(peer.parse().unwrap(), &headers, &trusted)
            .0
            .to_string()
    }

    #[test]
    fn forwarded_addresses_cannot_be_forged() {
        // Pengunjung yang terhubung langsung tidak bisa menyamar.
        assert_eq!(identified("203.0.113.9", &["1.1.1.1"]), "203.0.113.9");
        // Di belakang proxy, hanya alamat yang ditambahkan proxy yang dipakai.
        assert_eq!(
            identified("127.0.0.1", &["1.1.1.1, 203.0.113.9"]),
            "203.0.113.9"
        );
        assert_eq!(
            identified("127.0.0.1", &["1.1.1.1", "203.0.113.9, 10.0.0.3"]),
            "203.0.113.9"
        );
        assert_eq!(identified("127.0.0.1", &["palsu"]), "127.0.0.1");
        assert_eq!(identified("127.0.0.1", &[]), "127.0.0.1");
        assert_eq!(
            identified("2001:db8:1:2:3:4:5:6", &[]),
            identified("2001:db8:1:2::1", &[])
        );
    }

    #[test]
    fn budgets_are_per_client_and_refill() {
        let limiter = limiter();
        let start = Instant::now();
        let login = |client, now| limiter.spend(Action::Login, client, 1.0, 1.0, now);
        for _ in 0..30 {
            assert!(login(client(1), start).is_ok());
        }
        let Err(AppError::RateLimited { retry_after }) = login(client(1), start) else {
            panic!("harus ditolak");
        };
        assert_eq!(retry_after, 10);
        assert!(login(client(2), start).is_ok());
        let later = start + Duration::from_secs(retry_after);
        assert!(login(client(1), later).is_ok());
        assert!(login(client(1), later).is_err());
    }

    #[test]
    fn upload_quota_counts_bytes() {
        let limiter = limiter();
        limiter.check_upload_quota(client(1)).unwrap();
        limiter.charge_upload(client(1), 201 * 1024 * 1024);
        assert!(limiter.check_upload_quota(client(1)).is_err());
        assert!(limiter.check_upload_quota(client(2)).is_ok());
    }

    #[test]
    fn upload_slots_return_when_dropped() {
        let limiter = limiter();
        let slots: Vec<_> = (0..4)
            .map(|_| limiter.upload_slot(client(1)).unwrap())
            .collect();
        assert!(limiter.upload_slot(client(1)).is_err());
        assert!(limiter.upload_slot(client(2)).is_ok());
        drop(slots);
        assert!(limiter.upload_slot(client(1)).is_ok());
        assert!(lock(&limiter.uploading).is_empty());
    }

    #[test]
    fn simultaneous_starts_see_each_other() {
        let limiter = limiter();
        let now = Instant::now();
        let (first, second) = (Uuid::new_v4(), Uuid::new_v4());
        let (kept, others, reserved) = limiter.note_job(client(1), first, now);
        assert_eq!((others.len(), reserved), (0, 0));
        let (dropped, others, reserved) = limiter.note_job(client(1), second, now);
        assert_eq!((others.len(), reserved), (0, 1));
        drop(dropped);
        kept.started();
        let (_, others, reserved) = limiter.note_job(client(1), second, now);
        assert_eq!((others, reserved), (vec![first], 0));
        // Memproses ulang dokumen yang sama tidak menghitung dirinya sendiri.
        let (_, others, reserved) = limiter.note_job(client(1), first, now);
        assert_eq!((others.len(), reserved), (0, 0));
        let (_, others, _) = limiter.note_job(client(1), second, now + JOB_MEMORY);
        assert!(others.is_empty());
    }
}
