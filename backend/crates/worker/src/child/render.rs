//! Merender halaman PDF menjadi gambar.

use std::{ffi::OsString, fs::File, io::BufWriter, path::Path};

use image::{DynamicImage, ImageReader, codecs::jpeg::JpegEncoder};
use pdfium_render::prelude::PdfRenderConfig;

use super::{Refusal, Result, extract};

/// Kira-kira A2 pada 300 dpi.
const MAX_PIXELS: f32 = 50_000_000.0;
const JPEG_QUALITY: u8 = 90;

/// `<pustaka pdfium> <jpeg|png> <dpi> <halaman, dipisah koma> <input> <awalan output>`
pub fn run(args: &[OsString]) -> Result<()> {
    let [library, format, dpi, pages, input, prefix] = args else {
        return Err("argumen tidak lengkap".into());
    };
    let jpeg = format == "jpeg";
    let scale = dpi.to_str().ok_or("dpi")?.parse::<f32>()? / 72.0;
    let pdfium = extract::open(Path::new(library))?;
    let document = extract::load(&pdfium, Path::new(input))?;
    let config = PdfRenderConfig::new()
        .scale_page_by_factor(scale)
        .render_form_data(true);
    for (number, index) in pages.to_str().ok_or("halaman")?.split(',').zip(1..) {
        let page = document.pages().get(number.parse::<i32>()? - 1)?;
        let (width, height) = (page.width().value * scale, page.height().value * scale);
        if width * height > MAX_PIXELS {
            return Err(Refusal::ImageTooLarge.into());
        }
        let picture = page.render_with_config(&config)?.as_image()?;
        let picture = DynamicImage::ImageRgb8(picture.to_rgb8());
        let mut output = prefix.clone();
        output.push(format!("{index:04}"));
        save(&picture, Path::new(&output), jpeg)?;
    }
    Ok(())
}

fn save(picture: &DynamicImage, output: &Path, jpeg: bool) -> Result<()> {
    let mut file = BufWriter::new(File::create_new(output)?);
    if jpeg {
        picture.write_with_encoder(JpegEncoder::new_with_quality(&mut file, JPEG_QUALITY))?;
    } else {
        picture.write_to(&mut file, image::ImageFormat::Png)?;
    }
    file.into_inner().map_err(|error| error.into_error())?;
    // Dibuka ulang supaya file yang terpotong tidak pernah dirilis.
    let written = ImageReader::open(output)?.with_guessed_format()?.decode()?;
    if (written.width(), written.height()) != (picture.width(), picture.height()) {
        return Err("ukuran gambar berubah".into());
    }
    Ok(())
}
