//! Mencari halaman tanpa isi yang terlihat, supaya hasil perbaikan dilaporkan apa adanya.

use std::{ffi::OsString, path::Path};

use pdfium_render::prelude::PdfRenderConfig;

use super::{Result, extract};

/// Cukup untuk melihat apakah ada sesuatu di halaman.
const LONGEST_SIDE: f32 = 400.0;

/// `<pustaka pdfium> <input>`. Mencetak nomor halaman kosong, dipisah spasi.
pub fn run(args: &[OsString]) -> Result<()> {
    let [library, input] = args else {
        return Err("argumen tidak lengkap".into());
    };
    let pdfium = extract::open(Path::new(library))?;
    let document = extract::load(&pdfium, Path::new(input))?;
    let mut blank = Vec::new();
    for (page, number) in document.pages().iter().zip(1..) {
        let longest = page.width().value.max(page.height().value).max(1.0);
        let config = PdfRenderConfig::new()
            .scale_page_by_factor(LONGEST_SIDE / longest)
            .render_form_data(true);
        let picture = page.render_with_config(&config)?.as_image()?.to_rgb8();
        let mut pixels = picture.pixels();
        let first = pixels.next();
        if pixels.all(|pixel| Some(pixel) == first) {
            blank.push(number.to_string());
        }
    }
    println!("{}", blank.join(" "));
    Ok(())
}
