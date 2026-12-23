//! Menulis XLSX: setiap tabel menjadi sel, dengan angka sebagai angka.

use std::path::Path;

use pdf_studio_core::processing::options::NumberFormat;
use rust_xlsxwriter::{Format, FormatAlign, FormatBorder, Workbook, Worksheet};

use super::{
    Refusal, Result,
    layout::{Cell, Page, Table, find_tables},
    numbers::{self, Kind, Number},
    ooxml,
};

const MAX_COLUMNS: usize = 16_384;

pub fn write(pages: Vec<Page>, format: NumberFormat, output: &Path) -> Result<()> {
    let tables: Vec<Vec<Table>> = pages.iter().map(|page| find_tables(page).0).collect();
    if tables.iter().all(Vec::is_empty) {
        return Err(Refusal::NoTables.into());
    }
    let format = match format {
        NumberFormat::Auto => {
            let texts: Vec<_> = tables
                .iter()
                .flatten()
                .flat_map(|table| &table.cells)
                .map(Cell::text)
                .collect();
            numbers::detect(texts.iter().map(String::as_str))
        }
        chosen => chosen,
    };

    let mut workbook = Workbook::new();
    for (tables, number) in tables.iter().zip(1..) {
        if tables.is_empty() {
            continue;
        }
        let sheet = workbook
            .add_worksheet()
            .set_name(format!("Halaman {number}"))?;
        let mut top = 0;
        for table in tables {
            write_table(sheet, table, top, format)?;
            top += table.rows.len() as u32 + 1;
        }
        set_widths(sheet, tables)?;
    }
    workbook.save(output)?;
    ooxml::verify(output, "xl/workbook.xml")
}

fn set_widths(sheet: &mut Worksheet, tables: &[Table]) -> Result<()> {
    let count = tables.iter().map(|table| table.columns.len()).max();
    for column in 0..count.unwrap_or(0).min(MAX_COLUMNS) {
        let points = tables
            .iter()
            .filter_map(|table| table.columns.get(column))
            .fold(0.0_f32, |a, b| a.max(*b));
        // Satu satuan lebar Excel kira-kira 5,25 point.
        let width = f64::from(points / 5.25).clamp(8.0, 80.0);
        sheet.set_column_width(column as u16, width)?;
    }
    Ok(())
}

fn write_table(sheet: &mut Worksheet, table: &Table, top: u32, format: NumberFormat) -> Result<()> {
    let bordered = |base: Format| {
        if table.bordered {
            base.set_border(FormatBorder::Thin)
        } else {
            base
        }
    };
    for cell in &table.cells {
        if cell.column + cell.columns > MAX_COLUMNS {
            continue;
        }
        let row = top + cell.row as u32;
        let column = cell.column as u16;
        let text = cell.text();
        let bold = cell
            .lines
            .iter()
            .flat_map(|line| &line.spans)
            .all(|span| span.style.bold);
        let mut style = bordered(Format::new().set_align(FormatAlign::Top));
        if bold && !text.is_empty() {
            style = style.set_bold();
        }
        let number = numbers::parse(&text, format);
        if let Some(number) = number {
            style = style.set_num_format(pattern(number));
        } else {
            style = style.set_text_wrap();
        }
        if cell.rows * cell.columns > 1 {
            let last = (row + cell.rows as u32 - 1, column + cell.columns as u16 - 1);
            sheet.merge_range(row, column, last.0, last.1, "", &style)?;
        }
        // Selalu ditulis sebagai teks atau angka, tidak pernah sebagai formula.
        match number {
            Some(number) => sheet.write_number_with_format(row, column, number.value, &style)?,
            None => sheet.write_string_with_format(row, column, text, &style)?,
        };
    }
    Ok(())
}

fn pattern(number: Number) -> String {
    let mut pattern = String::from(if number.grouped { "#,##0" } else { "0" });
    if number.decimals > 0 {
        pattern.push('.');
        pattern.push_str(&"0".repeat(number.decimals));
    }
    match number.kind {
        Kind::Plain => pattern,
        Kind::Percent => pattern + "%",
        Kind::Rupiah => format!("\"Rp\" {pattern}"),
    }
}
