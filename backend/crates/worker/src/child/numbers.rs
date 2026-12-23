//! Membaca angka dari teks tabel. Nilai yang meragukan dibiarkan sebagai teks.

use pdf_studio_core::processing::options::NumberFormat;

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Kind {
    Plain,
    Percent,
    Rupiah,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Number {
    pub value: f64,
    pub decimals: usize,
    pub grouped: bool,
    pub kind: Kind,
}

/// Excel menyimpan paling banyak 15 digit; lebih dari itu akan berubah diam-diam.
const MAX_DIGITS: usize = 15;

/// Menebak gaya penulisan dari nilai yang hanya punya satu arti, misalnya "1.234,56".
pub fn detect<'a>(texts: impl Iterator<Item = &'a str>) -> NumberFormat {
    let (mut indonesian, mut english) = (0, 0);
    for text in texts {
        let (body, _, _) = strip(text);
        let id = read(body, ',', '.').is_some();
        let en = read(body, '.', ',').is_some();
        match (id, en) {
            (true, false) => indonesian += 1,
            (false, true) => english += 1,
            _ => {}
        }
    }
    match (indonesian, english) {
        (0, 0) => NumberFormat::Auto,
        (id, en) if id > en => NumberFormat::Indonesian,
        (id, en) if en > id => NumberFormat::English,
        _ => NumberFormat::Auto,
    }
}

/// `format` `Auto` berarti dokumen tidak memberi petunjuk; angka bermakna ganda tetap teks.
pub fn parse(text: &str, format: NumberFormat) -> Option<Number> {
    let (body, negative, kind) = strip(text);
    let indonesian = read(body, ',', '.');
    let english = read(body, '.', ',');
    let (value, decimals, grouped) = match format {
        NumberFormat::Indonesian => indonesian?,
        NumberFormat::English => english?,
        NumberFormat::Auto => match (indonesian, english) {
            (Some(a), Some(b)) if a == b => a,
            (Some(only), None) | (None, Some(only)) => only,
            _ => return None,
        },
    };
    let value = if negative { -value } else { value };
    Some(Number {
        value: if kind == Kind::Percent {
            value / 100.0
        } else {
            value
        },
        decimals,
        grouped,
        kind,
    })
}

fn strip(text: &str) -> (&str, bool, Kind) {
    let mut body = text.trim();
    let mut kind = Kind::Plain;
    if let Some(rest) = body.strip_prefix("Rp") {
        body = rest.trim_start_matches('.').trim_start();
        kind = Kind::Rupiah;
    }
    let negative = body.starts_with(['-', '−']);
    body = body.trim_start_matches(['-', '−']);
    if kind == Kind::Plain
        && let Some(rest) = body.strip_suffix('%')
    {
        body = rest.trim_end();
        kind = Kind::Percent;
    }
    (body, negative, kind)
}

fn read(body: &str, decimal: char, group: char) -> Option<(f64, usize, bool)> {
    let (whole, fraction) = match body.split_once(decimal) {
        Some((whole, fraction)) => (whole, Some(fraction)),
        None => (body, None),
    };
    let digits = |text: &str| !text.is_empty() && text.bytes().all(|b| b.is_ascii_digit());
    if fraction.is_some_and(|fraction| !digits(fraction)) {
        return None;
    }
    let groups: Vec<_> = whole.split(group).collect();
    let grouped = groups.len() > 1;
    let valid = groups.iter().enumerate().all(|(index, part)| {
        digits(part) && (!grouped || part.len() == 3 || (index == 0 && part.len() < 3))
    });
    // Nol di depan menandai kode, nomor telepon, atau NIK.
    if !valid || (whole.len() > 1 && whole.starts_with('0')) {
        return None;
    }
    let fraction = fraction.unwrap_or_default();
    let plain: String = groups.concat();
    if plain.len() + fraction.len() > MAX_DIGITS {
        return None;
    }
    let value = format!("{plain}.{fraction}0").parse().ok()?;
    Some((value, fraction.len(), grouped))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn numbers_follow_the_document_style() {
        let value = |text, format| parse(text, format).map(|number| number.value);
        let (id, en, auto) = (
            NumberFormat::Indonesian,
            NumberFormat::English,
            NumberFormat::Auto,
        );
        assert_eq!(value("1.234,56", auto), Some(1234.56));
        assert_eq!(value("1,234.56", auto), Some(1234.56));
        assert_eq!(value("1500", auto), Some(1500.0));
        // Bisa berarti seribu dua ratus atau satu koma dua.
        assert_eq!(value("1.200", auto), None);
        assert_eq!(value("1.200", id), Some(1200.0));
        assert_eq!(value("1.200", en), Some(1.2));
        assert_eq!(value("Rp 2.500.000", id), Some(2_500_000.0));
        assert_eq!(value("-12,5%", auto), Some(-0.125));
        for text in [
            "0812345",
            "3201234567890001",
            "12/05/2024",
            "1.2.3",
            "",
            "-",
            "A1",
            "12,",
        ] {
            assert_eq!(value(text, id), None, "{text}");
        }
        assert_eq!(detect(["1.200", "7,5", "x"].into_iter()), id);
        assert_eq!(detect(["1.200", "300"].into_iter()), auto);
        assert_eq!(detect(["1,234,567", "1.200"].into_iter()), en);
    }
}
