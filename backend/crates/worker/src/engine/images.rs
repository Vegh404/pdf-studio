//! Mengecilkan gambar di dalam PDF dengan lopdf. Dijalankan sebagai proses anak.
//!
//! Hanya gambar RGB dan abu-abu 8-bit yang disentuh. Jenis lain (mask, CMYK, indexed, 1-bit,
//! JPEG 2000) dibiarkan utuh, karena mengubahnya berisiko merusak tampilan.

use std::{collections::HashSet, ffi::OsString, path::Path};

use image::{
    DynamicImage, GrayImage, ImageReader, Limits, RgbImage, codecs::jpeg::JpegEncoder,
    imageops::FilterType,
};
use lopdf::{Dictionary, Document, Object, ObjectId, Stream};
use pdf_studio_core::{errors::AppError, processing::options::CompressPreset};

use super::Run;

pub const COMMAND: &str = "compress-images";
const MAX_PIXELS: u64 = 80_000_000;
const DEFAULT_PAGE_POINTS: f32 = 842.0;
/// Penggantian harus benar-benar berarti, karena setiap kompresi ulang menurunkan mutu.
const WORTHWHILE: f64 = 0.9;

#[derive(Debug, Clone, Copy)]
struct Quality {
    dpi: f32,
    jpeg: u8,
}

fn quality(preset: CompressPreset) -> Option<Quality> {
    match preset {
        CompressPreset::Light => None,
        CompressPreset::Balanced => Some(Quality {
            dpi: 150.0,
            jpeg: 75,
        }),
        CompressPreset::High => Some(Quality {
            dpi: 96.0,
            jpeg: 55,
        }),
    }
}

impl Run<'_> {
    /// `false` jika preset ini tidak mengubah gambar atau dokumennya tidak bisa diolah lopdf.
    pub async fn shrink_images(
        &self,
        input: &Path,
        output: &Path,
        preset: CompressPreset,
    ) -> Result<bool, AppError> {
        let Some(quality) = quality(preset) else {
            return Ok(false);
        };
        let args: [OsString; 5] = [
            COMMAND.into(),
            input.into(),
            output.into(),
            quality.dpi.to_string().into(),
            quality.jpeg.to_string().into(),
        ];
        let finished = self.exec(&self.engine.own_exe, args).await?;
        if !finished.status.success() {
            tracing::warn!("images left untouched; continuing with structure only");
        }
        Ok(finished.status.success())
    }
}

/// Titik masuk proses anak: `<input> <output> <dpi> <mutu>`.
pub fn run_command(args: &[OsString]) -> Result<(), Box<dyn std::error::Error>> {
    let [input, output, dpi, jpeg] = args else {
        return Err("argumen tidak lengkap".into());
    };
    let quality = Quality {
        dpi: dpi.to_str().ok_or("dpi")?.parse()?,
        jpeg: jpeg.to_str().ok_or("mutu")?.parse()?,
    };
    let mut document = Document::load(input)?;
    shrink(&mut document, quality);
    document.save(output)?;
    Ok(())
}

fn shrink(document: &mut Document, quality: Quality) -> usize {
    // Gambar tidak mungkin tampil lebih besar dari sisi terpanjang halaman terbesar.
    let inches = longest_page_side(document) / 72.0;
    let max_side = (inches * quality.dpi).clamp(64.0, 20_000.0) as u32;
    let masks = mask_ids(document);
    let ids: Vec<ObjectId> = document
        .objects
        .iter()
        .filter(|(id, object)| {
            !masks.contains(id)
                && object
                    .as_stream()
                    .is_ok_and(|stream| is_name(&stream.dict, b"Subtype", b"Image"))
        })
        .map(|(id, _)| *id)
        .collect();
    let mut replaced = 0;
    for id in ids {
        let smaller = document
            .get_object(id)
            .and_then(Object::as_stream)
            .ok()
            .and_then(|stream| recompress(document, stream, max_side, quality.jpeg));
        if let Some(stream) = smaller {
            document.objects.insert(id, Object::Stream(stream));
            replaced += 1;
        }
    }
    replaced
}

fn is_name(dict: &Dictionary, key: &[u8], expected: &[u8]) -> bool {
    dict.get(key)
        .and_then(Object::as_name)
        .is_ok_and(|name| name == expected)
}

/// Mask transparansi harus tetap lossless, jadi tidak ikut diolah.
fn mask_ids(document: &Document) -> HashSet<ObjectId> {
    document
        .objects
        .values()
        .filter_map(|object| object.as_stream().ok())
        .flat_map(|stream| [stream.dict.get(b"SMask"), stream.dict.get(b"Mask")])
        .filter_map(|value| value.and_then(Object::as_reference).ok())
        .collect()
}

fn longest_page_side(document: &Document) -> f32 {
    let longest = document
        .page_iter()
        .filter_map(|id| page_side(document, id))
        .fold(0.0, f32::max);
    if longest > 0.0 {
        longest
    } else {
        DEFAULT_PAGE_POINTS
    }
}

/// MediaBox bisa diwarisi dari node induk.
fn page_side(document: &Document, page: ObjectId) -> Option<f32> {
    let mut dict = document.get_dictionary(page).ok()?;
    for _ in 0..32 {
        if let Ok(found) = dict.get_deref(b"MediaBox", document) {
            let numbers: Vec<f32> = found
                .as_array()
                .ok()?
                .iter()
                .filter_map(|value| document.dereference(value).ok()?.1.as_float().ok())
                .collect();
            let [x0, y0, x1, y1] = numbers[..] else {
                return None;
            };
            return Some((x1 - x0).abs().max((y1 - y0).abs()));
        }
        dict = dict.get_deref(b"Parent", document).ok()?.as_dict().ok()?;
    }
    None
}

/// Jumlah kanal untuk ruang warna yang aman diolah.
fn channels(document: &Document, dict: &Dictionary) -> Option<u8> {
    match dict.get_deref(b"ColorSpace", document).ok()? {
        Object::Name(name) => match name.as_slice() {
            b"DeviceRGB" => Some(3),
            b"DeviceGray" => Some(1),
            _ => None,
        },
        Object::Array(parts) => match parts.first()?.as_name().ok()? {
            b"CalRGB" => Some(3),
            b"CalGray" => Some(1),
            b"ICCBased" => {
                let profile = document.dereference(parts.get(1)?).ok()?.1;
                match profile
                    .as_stream()
                    .ok()?
                    .dict
                    .get(b"N")
                    .ok()?
                    .as_i64()
                    .ok()?
                {
                    1 => Some(1),
                    3 => Some(3),
                    _ => None,
                }
            }
            _ => None,
        },
        _ => None,
    }
}

fn recompress(
    document: &Document,
    stream: &Stream,
    max_side: u32,
    jpeg_quality: u8,
) -> Option<Stream> {
    let dict = &stream.dict;
    // Kunci yang mengubah arti nilai piksel; JPEG lossy akan menggeser hasilnya.
    let is_mask = dict
        .get(b"ImageMask")
        .and_then(Object::as_bool)
        .unwrap_or(false);
    let color_key = dict
        .get_deref(b"Mask", document)
        .is_ok_and(|mask| mask.as_array().is_ok());
    let premultiplied = dict
        .get_deref(b"SMask", document)
        .and_then(Object::as_stream)
        .is_ok_and(|mask| mask.dict.has(b"Matte"));
    if is_mask || color_key || premultiplied || dict.has(b"Decode") {
        return None;
    }
    if dict
        .get(b"BitsPerComponent")
        .and_then(Object::as_i64)
        .ok()?
        != 8
    {
        return None;
    }
    let side = |key: &[u8]| {
        let value = dict
            .get_deref(key, document)
            .and_then(Object::as_i64)
            .ok()?;
        u32::try_from(value).ok().filter(|side| *side > 0)
    };
    let (width, height) = (side(b"Width")?, side(b"Height")?);
    if u64::from(width) * u64::from(height) > MAX_PIXELS {
        return None;
    }
    let channels = channels(document, dict)?;
    let picture = decode(stream, width, height, channels)?;

    let picture = if width.max(height) > max_side {
        picture.resize(max_side, max_side, FilterType::CatmullRom)
    } else {
        picture
    };
    let mut content = Vec::new();
    picture
        .write_with_encoder(JpegEncoder::new_with_quality(&mut content, jpeg_quality))
        .ok()?;
    if content.len() as f64 > stream.content.len() as f64 * WORTHWHILE {
        return None;
    }
    let mut dict = dict.clone();
    dict.remove(b"DecodeParms");
    dict.set("Filter", Object::Name(b"DCTDecode".to_vec()));
    dict.set("Width", i64::from(picture.width()));
    dict.set("Height", i64::from(picture.height()));
    Some(Stream::new(dict, content).with_compression(false))
}

fn decode(stream: &Stream, width: u32, height: u32, channels: u8) -> Option<DynamicImage> {
    match stream.filters().ok()?.as_slice() {
        [b"DCTDecode"] if !stream.dict.has(b"DecodeParms") => {
            let mut reader = ImageReader::with_format(
                std::io::Cursor::new(&stream.content),
                image::ImageFormat::Jpeg,
            );
            let mut limits = Limits::default();
            limits.max_image_width = Some(width);
            limits.max_image_height = Some(height);
            reader.limits(limits);
            let picture = reader.decode().ok()?;
            let expected = matches!(
                (&picture, channels),
                (DynamicImage::ImageRgb8(_), 3) | (DynamicImage::ImageLuma8(_), 1)
            );
            (expected && picture.width() == width && picture.height() == height).then_some(picture)
        }
        [b"FlateDecode"] => {
            let size = width as usize * height as usize * usize::from(channels);
            // Sedikit kelonggaran untuk byte sisa di akhir stream.
            let mut pixels = stream.decompressed_content_with_limit(size + 4096).ok()?;
            if pixels.len() < size {
                return None;
            }
            pixels.truncate(size);
            if channels == 3 {
                RgbImage::from_raw(width, height, pixels).map(DynamicImage::ImageRgb8)
            } else {
                GrayImage::from_raw(width, height, pixels).map(DynamicImage::ImageLuma8)
            }
        }
        _ => None,
    }
}
