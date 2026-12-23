//! Isi editan PDF.
//!
//! Koordinat memakai point dengan nol di kiri atas halaman seperti yang terlihat pembaca: setelah
//! crop dan rotasi asli dokumen, tetapi sebelum putaran tambahan dari editor. Frontend memakai
//! ruang yang sama untuk pratinjau, jadi zoom dan putaran tidak memengaruhi posisi hasil ekspor.

use std::collections::HashSet;

use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

use crate::{errors::AppError, fonts::FontFamily};

const MAX_OBJECTS: usize = 10_000;
const MAX_POINTS: usize = 100_000;
const MAX_TEXT_CHARS: usize = 200_000;
/// Halaman PDF tidak boleh lebih besar dari 14.400 point.
const MAX_COORDINATE: f32 = 20_000.0;
const MIN_CROP: f32 = 10.0;

/// Satu halaman yang dipertahankan. Halaman yang tidak disebut akan terhapus.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct PageEdit {
    pub page: u32,
    /// Putaran tambahan searah jarum jam: 0, 90, 180, atau 270.
    #[serde(default)]
    pub rotate: u16,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub crop: Option<Area>,
    /// Digambar berurutan; yang terakhir berada paling atas.
    #[serde(default)]
    pub objects: Vec<EditObject>,
}

impl PageEdit {
    /// Isi halaman ini berubah, bukan hanya diputar.
    pub fn draws(&self) -> bool {
        self.crop.is_some() || !self.objects.is_empty()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct Area {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, ToSchema)]
#[serde(tag = "type", rename_all = "snake_case", deny_unknown_fields)]
pub enum EditObject {
    Text {
        /// Sudut kiri atas teks, sekaligus titik putarnya.
        x: f32,
        y: f32,
        /// Derajat searah jarum jam.
        #[serde(default)]
        angle: f32,
        text: String,
        size: f32,
        #[serde(default)]
        font: FontFamily,
        #[serde(default)]
        bold: bool,
        color: Color,
        #[serde(default = "opaque")]
        opacity: f32,
    },
    Image {
        x: f32,
        y: f32,
        #[serde(default)]
        angle: f32,
        width: f32,
        height: f32,
        /// Gambar yang diunggah lewat `/api/jobs/{job_id}/images`.
        file_id: Uuid,
        #[serde(default = "opaque")]
        opacity: f32,
    },
    /// Kotak berwarna: penutup, sorotan, garis bawah, dan coretan.
    Rect {
        x: f32,
        y: f32,
        width: f32,
        height: f32,
        color: Color,
        #[serde(default = "opaque")]
        opacity: f32,
        /// Warna menyatu dengan isi di bawahnya, seperti stabilo.
        #[serde(default)]
        multiply: bool,
    },
    /// Goresan tangan. Setiap goresan adalah deretan titik `[x, y]`.
    Ink {
        #[schema(value_type = Vec<Vec<Vec<f32>>>)]
        strokes: Vec<Vec<[f32; 2]>>,
        width: f32,
        color: Color,
        #[serde(default = "opaque")]
        opacity: f32,
    },
}

fn opaque() -> f32 {
    1.0
}

/// Ditulis `#rrggbb`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(try_from = "String", into = "String")]
#[schema(value_type = String, example = "#1d4ed8")]
pub struct Color(pub [u8; 3]);

impl TryFrom<String> for Color {
    type Error = &'static str;

    fn try_from(text: String) -> Result<Self, Self::Error> {
        let mut rgb = [0; 3];
        let digits = text.strip_prefix('#').ok_or("warna harus #rrggbb")?;
        if digits.len() != 6 {
            return Err("warna harus #rrggbb");
        }
        hex::decode_to_slice(digits, &mut rgb).map_err(|_| "warna harus #rrggbb")?;
        Ok(Self(rgb))
    }
}

impl From<Color> for String {
    fn from(color: Color) -> Self {
        format!("#{}", hex::encode(color.0))
    }
}

/// Gambar yang dipakai, tanpa pengulangan.
pub fn image_ids(pages: &[PageEdit]) -> HashSet<Uuid> {
    pages
        .iter()
        .flat_map(|page| &page.objects)
        .filter_map(|object| match object {
            EditObject::Image { file_id, .. } => Some(*file_id),
            _ => None,
        })
        .collect()
}

pub(super) fn validate(pages: &[PageEdit], max_pages: u32) -> Result<(), AppError> {
    let invalid = |message| Err(AppError::InvalidOptions(message));
    if pages.is_empty() {
        return invalid("Sisakan minimal satu halaman.");
    }
    if pages.len() > max_pages as usize {
        return Err(AppError::TooManyPages { max: max_pages });
    }
    if pages[0].page == 0 || !pages.is_sorted_by(|a, b| a.page < b.page) {
        return invalid("Halaman harus berurutan dan tidak boleh berulang.");
    }
    let (mut objects, mut points, mut chars) = (0, 0, 0);
    for page in pages {
        if !matches!(page.rotate, 0 | 90 | 180 | 270) {
            return invalid("Putaran halaman harus kelipatan 90 derajat.");
        }
        if let Some(area) = page.crop
            && !(within(&[area.x, area.y, area.width, area.height])
                && area.width >= MIN_CROP
                && area.height >= MIN_CROP)
        {
            return invalid("Area crop tidak valid.");
        }
        objects += page.objects.len();
        for object in &page.objects {
            if !object.is_valid() {
                return invalid("Ada objek dengan ukuran atau posisi yang tidak valid.");
            }
            match object {
                EditObject::Text { text, .. } => chars += text.chars().count(),
                EditObject::Ink { strokes, .. } => {
                    points += strokes.iter().map(Vec::len).sum::<usize>()
                }
                EditObject::Image { .. } | EditObject::Rect { .. } => {}
            }
        }
    }
    if objects > MAX_OBJECTS || points > MAX_POINTS || chars > MAX_TEXT_CHARS {
        return invalid("Terlalu banyak objek di dokumen ini.");
    }
    Ok(())
}

/// Angka besar di JSON bisa menjadi tak hingga setelah dibaca sebagai `f32`.
fn within(values: &[f32]) -> bool {
    values.iter().all(|value| value.abs() <= MAX_COORDINATE)
}

fn positive(values: &[f32]) -> bool {
    within(values) && values.iter().all(|value| *value > 0.0)
}

impl EditObject {
    fn is_valid(&self) -> bool {
        let opacity = match self {
            Self::Text { opacity, .. }
            | Self::Image { opacity, .. }
            | Self::Rect { opacity, .. }
            | Self::Ink { opacity, .. } => *opacity,
        };
        (0.0..=1.0).contains(&opacity)
            && match self {
                Self::Text {
                    x,
                    y,
                    angle,
                    text,
                    size,
                    ..
                } => {
                    within(&[*x, *y, *angle])
                        && (1.0..=1000.0).contains(size)
                        && !text.chars().any(|c| c.is_control() && c != '\n')
                }
                Self::Image {
                    x,
                    y,
                    angle,
                    width,
                    height,
                    ..
                } => within(&[*x, *y, *angle]) && positive(&[*width, *height]),
                Self::Rect {
                    x,
                    y,
                    width,
                    height,
                    ..
                } => within(&[*x, *y]) && positive(&[*width, *height]),
                Self::Ink { strokes, width, .. } => {
                    positive(&[*width]) && strokes.iter().flatten().all(|point| within(point))
                }
            }
    }
}
