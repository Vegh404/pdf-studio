//! Font untuk teks yang ditambahkan editor.
//!
//! Browser mengambil file yang sama lewat API, sehingga lebar teks di pratinjau persis sama
//! dengan hasil ekspor. Lisensi: SIL Open Font License 1.1, lihat `fonts/LICENSE`.

use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

#[derive(
    Debug,
    Clone,
    Copy,
    Default,
    PartialEq,
    Eq,
    Hash,
    PartialOrd,
    Ord,
    Serialize,
    Deserialize,
    ToSchema,
)]
#[serde(rename_all = "snake_case")]
pub enum FontFamily {
    #[default]
    Sans,
    Serif,
    Mono,
}

/// Jarak antarbaris dan letak garis dasar baris pertama, relatif terhadap ukuran font.
/// Editor di frontend memakai angka yang sama.
pub const LINE_HEIGHT: f32 = 1.2;
pub const FIRST_BASELINE: f32 = 0.95;

pub struct Font {
    /// Nama di alamat unduhan, misalnya `sans-bold`.
    pub id: &'static str,
    pub postscript_name: &'static str,
    pub data: &'static [u8],
}

macro_rules! font {
    ($id:literal, $name:literal) => {
        Font {
            id: $id,
            postscript_name: $name,
            data: include_bytes!(concat!("../fonts/", $name, ".ttf")),
        }
    };
}

static FONTS: [Font; 6] = [
    font!("sans", "LiberationSans-Regular"),
    font!("sans-bold", "LiberationSans-Bold"),
    font!("serif", "LiberationSerif-Regular"),
    font!("serif-bold", "LiberationSerif-Bold"),
    font!("mono", "LiberationMono-Regular"),
    font!("mono-bold", "LiberationMono-Bold"),
];

pub fn font(family: FontFamily, bold: bool) -> &'static Font {
    &FONTS[family as usize * 2 + usize::from(bold)]
}

pub fn find(id: &str) -> Option<&'static Font> {
    FONTS.iter().find(|font| font.id == id)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn families_point_to_their_own_files() {
        assert_eq!(font(FontFamily::Sans, false).id, "sans");
        assert_eq!(font(FontFamily::Serif, true).id, "serif-bold");
        assert_eq!(font(FontFamily::Mono, true).id, "mono-bold");
        assert!(find("comic").is_none());
    }
}
