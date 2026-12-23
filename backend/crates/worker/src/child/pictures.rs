//! Menyatukan gambar JPG dan PNG menjadi PDF, satu gambar per halaman.

use std::{
    ffi::{OsStr, OsString},
    io::Cursor,
    path::Path,
};

use image::{
    DynamicImage, ImageDecoder, ImageFormat, ImageReader, Limits, codecs::jpeg::JpegEncoder,
    metadata::Orientation,
};
use lopdf::{Document, Object, ObjectId, Stream, dictionary};

use super::{Refusal, Result};

const MAX_PIXELS: u64 = 100_000_000;
const MAX_DECODE_BYTES: u64 = 512 * 1024 * 1024;
const JPEG_QUALITY: u8 = 92;
const A4: (f32, f32) = (595.0, 842.0);
const A4_MARGIN: f32 = 28.0;
/// Ukuran layar standar: 96 piksel per inci.
const POINTS_PER_PIXEL: f32 = 0.75;

struct Prepared {
    width: u32,
    height: u32,
    image: Stream,
    mask: Option<Stream>,
}

/// `<fit|a4> <output> <input>...`. Mencetak nomor gambar yang sedang diolah, supaya induknya tahu
/// gambar mana yang bermasalah.
pub fn run(args: &[OsString]) -> Result<()> {
    let [size, output, inputs @ ..] = args else {
        return Err("argumen tidak lengkap".into());
    };
    let mut document = Document::with_version("1.7");
    let tree = document.new_object_id();
    let mut kids: Vec<Object> = Vec::new();
    for (input, number) in inputs.iter().zip(1..) {
        println!("{number}");
        let picture = prepare(std::fs::read(input)?)?;
        kids.push(add_page(&mut document, tree, picture, size == OsStr::new("a4")).into());
    }
    let count = kids.len() as i64;
    document.objects.insert(
        tree,
        dictionary! { "Type" => "Pages", "Kids" => kids, "Count" => count }.into(),
    );
    let catalog = document.add_object(dictionary! { "Type" => "Catalog", "Pages" => tree });
    document.trailer.set("Root", catalog);
    document.save(Path::new(output))?;
    Ok(())
}

fn prepare(content: Vec<u8>) -> Result<Prepared> {
    let mut reader = ImageReader::new(Cursor::new(&content)).with_guessed_format()?;
    let format = reader.format().ok_or(Refusal::Corrupt)?;
    let mut limits = Limits::default();
    limits.max_alloc = Some(MAX_DECODE_BYTES);
    reader.limits(limits);
    let mut decoder = reader.into_decoder().map_err(|_| Refusal::Corrupt)?;
    let (width, height) = decoder.dimensions();
    if u64::from(width) * u64::from(height) > MAX_PIXELS {
        return Err(Refusal::ImageTooLarge.into());
    }
    let orientation = decoder.orientation().unwrap_or(Orientation::NoTransforms);
    let mut picture = DynamicImage::from_decoder(decoder).map_err(|error| match error {
        image::ImageError::Limits(_) => Refusal::ImageTooLarge,
        _ => Refusal::Corrupt,
    })?;

    if format == ImageFormat::Jpeg {
        let space = match jpeg_channels(&content) {
            Some(1) => Some("DeviceGray"),
            Some(3) => Some("DeviceRGB"),
            _ => None,
        };
        if let (Some(space), Orientation::NoTransforms) = (space, orientation) {
            // Disisipkan apa adanya, tanpa menurunkan mutu.
            return Ok(Prepared {
                width,
                height,
                image: stream(width, height, space, Some("DCTDecode"), content),
                mask: None,
            });
        }
        picture.apply_orientation(orientation);
        let picture = DynamicImage::ImageRgb8(picture.into_rgb8());
        let mut bytes = Vec::new();
        picture.write_with_encoder(JpegEncoder::new_with_quality(&mut bytes, JPEG_QUALITY))?;
        let (width, height) = (picture.width(), picture.height());
        return Ok(Prepared {
            width,
            height,
            image: stream(width, height, "DeviceRGB", Some("DCTDecode"), bytes),
            mask: None,
        });
    }

    picture.apply_orientation(orientation);
    let (width, height) = (picture.width(), picture.height());
    let mask = if picture.color().has_alpha() {
        let alpha: Vec<u8> = picture
            .to_rgba8()
            .pixels()
            .map(|pixel| pixel.0[3])
            .collect();
        alpha
            .iter()
            .any(|value| *value != u8::MAX)
            .then(|| packed(stream(width, height, "DeviceGray", None, alpha)))
            .transpose()?
    } else {
        None
    };
    let pixels = picture.into_rgb8().into_raw();
    Ok(Prepared {
        width,
        height,
        image: packed(stream(width, height, "DeviceRGB", None, pixels))?,
        mask,
    })
}

fn stream(width: u32, height: u32, space: &str, filter: Option<&str>, bytes: Vec<u8>) -> Stream {
    let mut dict = dictionary! {
        "Type" => "XObject", "Subtype" => "Image",
        "Width" => i64::from(width), "Height" => i64::from(height),
        "ColorSpace" => space, "BitsPerComponent" => 8,
    };
    if let Some(filter) = filter {
        dict.set("Filter", filter);
    }
    Stream::new(dict, bytes)
}

fn packed(mut stream: Stream) -> Result<Stream> {
    stream.compress()?;
    Ok(stream)
}

/// Jumlah kanal dari penanda SOF. JPEG CMYK harus dikonversi dulu.
fn jpeg_channels(content: &[u8]) -> Option<u8> {
    let mut at = 2;
    loop {
        let [marker, kind, high, low] = *content.get(at..at + 4)? else {
            return None;
        };
        if marker != 0xff {
            return None;
        }
        if kind == 0xff {
            at += 1;
            continue;
        }
        // SOF0 sampai SOF15, kecuali DHT, JPG, dan DAC.
        if (0xc0..=0xcf).contains(&kind) && !matches!(kind, 0xc4 | 0xc8 | 0xcc) {
            return content.get(at + 9).copied();
        }
        at += 2 + usize::from(u16::from_be_bytes([high, low]));
    }
}

/// Menambahkan gambar ke dokumen yang sudah ada, tegak menurut data EXIF-nya.
pub fn embed(document: &mut Document, content: Vec<u8>) -> Result<ObjectId> {
    let picture = prepare(content)?;
    Ok(add_image(document, picture))
}

fn add_image(document: &mut Document, picture: Prepared) -> ObjectId {
    let mut image = picture.image;
    if let Some(mask) = picture.mask {
        let mask = document.add_object(mask);
        image.dict.set("SMask", mask);
    }
    document.add_object(image)
}

fn add_page(document: &mut Document, tree: ObjectId, picture: Prepared, a4: bool) -> ObjectId {
    let (width, height) = (picture.width as f32, picture.height as f32);
    let (page, scale) = if a4 {
        let page = if width > height { (A4.1, A4.0) } else { A4 };
        let room = (page.0 - A4_MARGIN * 2.0, page.1 - A4_MARGIN * 2.0);
        // Gambar kecil tidak dibesarkan melewati satu point per piksel.
        (page, (room.0 / width).min(room.1 / height).min(1.0))
    } else {
        // Foto besar dibatasi sepanjang A4, supaya halamannya tetap wajar saat dicetak.
        let scale = POINTS_PER_PIXEL.min(A4.1 / width.max(height));
        let side = |pixels: f32| (pixels * scale).max(3.0);
        ((side(width), side(height)), scale)
    };
    let (w, h) = (width * scale, height * scale);
    let (x, y) = ((page.0 - w) / 2.0, (page.1 - h) / 2.0);

    let image = add_image(document, picture);
    let draw = format!("q {w:.3} 0 0 {h:.3} {x:.3} {y:.3} cm /Gambar Do Q");
    let content = document.add_object(Stream::new(dictionary! {}, draw.into_bytes()));
    document.add_object(dictionary! {
        "Type" => "Page", "Parent" => tree, "Contents" => content,
        "Resources" => dictionary! { "XObject" => dictionary! { "Gambar" => image } },
        "MediaBox" => vec![0.into(), 0.into(), page.0.into(), page.1.into()],
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn jpeg_channels_come_from_the_frame_header() {
        let mut gray = Vec::new();
        DynamicImage::new_luma8(8, 8)
            .write_to(&mut Cursor::new(&mut gray), ImageFormat::Jpeg)
            .unwrap();
        assert_eq!(jpeg_channels(&gray), Some(1));
        assert_eq!(jpeg_channels(&gray[..6]), None);
    }
}
