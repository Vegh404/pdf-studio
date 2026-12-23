//! Menulis DOCX: judul, paragraf, tabel, dan gambar sebagai elemen yang bisa diedit.

use std::path::Path;

use super::{
    Result,
    layout::{Align, Block, Page, Paragraph, Rect, Span, Table, analyse, body_size},
    ooxml::{self, Package, escape},
};

const TYPE: &str = "application/vnd.openxmlformats-officedocument.wordprocessingml";
const EMU_PER_POINT: f32 = 12_700.0;

fn twips(points: f32) -> i32 {
    (points * 20.0).round() as i32
}

struct Sheet {
    width: f32,
    height: f32,
    content: Rect,
    blocks: Vec<Block>,
}

/// Batas ukuran kertas Word: 0,1 sampai 22 inci.
const PAPER_POINTS: (f32, f32) = (7.2, 1584.0);

pub fn write(pages: Vec<Page>, output: &Path) -> Result<()> {
    let sheets: Vec<Sheet> = pages.into_iter().map(prepare).collect();
    let body = body_size(
        sheets
            .iter()
            .flat_map(|sheet| &sheet.blocks)
            .filter_map(|block| match block {
                Block::Paragraph(paragraph) => Some(paragraph),
                _ => None,
            }),
    );
    let headings = heading_sizes(&sheets, body);

    let mut package = Package::create(output)?;
    let mut links = vec![("styles", "styles.xml".to_owned())];
    let mut xml = String::new();
    for (index, sheet) in sheets.iter().enumerate() {
        let mut writer = Writer {
            xml: String::new(),
            headings: &headings,
            sheet,
            break_before: index > 0 && same_size(&sheets[index - 1], sheet),
            bottom: sheet.content.y0,
        };
        for block in &sheet.blocks {
            match block {
                Block::Paragraph(paragraph) => writer.paragraph(paragraph),
                Block::Table(table) => writer.table(table),
                Block::Picture(picture) => {
                    let name = package.picture("word/media", &picture.image)?;
                    links.push(("image", format!("media/{name}")));
                    writer.picture(picture.area, links.len());
                }
            }
        }
        if writer.break_before {
            // Halaman kosong tetap mendapat tempatnya sendiri.
            writer.empty();
        }
        xml.push_str(&writer.xml);
        // Bagian baru dimulai ketika ukuran kertas berubah.
        if sheets
            .get(index + 1)
            .is_some_and(|next| !same_size(sheet, next))
        {
            xml.push_str(&format!("<w:p><w:pPr>{}</w:pPr></w:p>", section(sheet)));
        }
    }
    let last = sheets.last().map(section).unwrap_or_default();
    package.part(
        "word/document.xml",
        &format!("{TYPE}.document.main+xml"),
        &format!(
            r#"<w:document xmlns:w="http://schemas.openxmlformats.org/wordprocessingml/2006/main" xmlns:r="{}" xmlns:wp="http://schemas.openxmlformats.org/drawingml/2006/wordprocessingDrawing" xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main" xmlns:pic="http://schemas.openxmlformats.org/drawingml/2006/picture"><w:body>{xml}{last}</w:body></w:document>"#,
            ooxml::OFFICE_RELATIONS
        ),
    )?;
    package.part(
        "word/styles.xml",
        &format!("{TYPE}.styles+xml"),
        &styles(body, &headings),
    )?;
    package.raw(
        "word/_rels/document.xml.rels",
        ooxml::relations(&links).as_bytes(),
    )?;
    package.raw(
        "_rels/.rels",
        ooxml::relations(&[("officeDocument", "word/document.xml")]).as_bytes(),
    )?;
    package.finish()?;
    ooxml::verify(output, "word/document.xml")
}

fn prepare(mut page: Page) -> Sheet {
    let (width, height) = (page.width, page.height);
    let paper = |side: f32| side.clamp(PAPER_POINTS.0, PAPER_POINTS.1);
    if page.glyph_count() > 0 {
        // Gambar latar sehalaman penuh akan mendorong semua teks ke halaman berikutnya.
        page.pictures
            .retain(|p| p.area.width() * p.area.height() < width * height * 0.8);
    }
    let blocks = analyse(page);
    let content = blocks
        .iter()
        .map(Block::area)
        .reduce(|a, b| Rect {
            x0: a.x0.min(b.x0),
            y0: a.y0.min(b.y0),
            x1: a.x1.max(b.x1),
            y1: a.y1.max(b.y1),
        })
        .unwrap_or(Rect {
            x0: 56.0,
            y0: 56.0,
            x1: width - 56.0,
            y1: height - 56.0,
        });
    Sheet {
        width: paper(width),
        height: paper(height),
        content,
        blocks,
    }
}

fn same_size(a: &Sheet, b: &Sheet) -> bool {
    (a.width - b.width).abs() < 2.0 && (a.height - b.height).abs() < 2.0
}

fn margins(sheet: &Sheet) -> (f32, f32, f32, f32) {
    // Pada halaman kecil, seperti label, 30% sisinya bisa lebih sempit dari margin terkecil.
    let limit = |value: f32, side: f32| value.max(18.0).min(side * 0.3);
    let left = limit(sheet.content.x0, sheet.width);
    let right = limit(sheet.width - sheet.content.x1, sheet.width);
    let top = limit(sheet.content.y0, sheet.height);
    // Bawah dibuat longgar supaya beda tinggi huruf tidak menambah halaman.
    let bottom = limit((sheet.height - sheet.content.y1) * 0.6, sheet.height);
    (left, right, top, bottom)
}

fn section(sheet: &Sheet) -> String {
    let (left, right, top, bottom) = margins(sheet);
    let landscape = if sheet.width > sheet.height {
        r#" w:orient="landscape""#
    } else {
        ""
    };
    format!(
        r#"<w:sectPr><w:pgSz w:w="{}" w:h="{}"{landscape}/><w:pgMar w:top="{}" w:right="{}" w:bottom="{}" w:left="{}" w:header="0" w:footer="0" w:gutter="0"/></w:sectPr>"#,
        twips(sheet.width),
        twips(sheet.height),
        twips(top),
        twips(right),
        twips(bottom),
        twips(left)
    )
}

/// Paling banyak tiga ukuran di atas teks isi, dari yang terbesar.
fn heading_sizes(sheets: &[Sheet], body: f32) -> Vec<f32> {
    let mut sizes: Vec<f32> = sheets
        .iter()
        .flat_map(|sheet| &sheet.blocks)
        .filter_map(|block| match block {
            Block::Paragraph(p) if is_heading(p, body) => Some((p.size * 2.0).round() / 2.0),
            _ => None,
        })
        .collect();
    sizes.sort_by(|a, b| b.total_cmp(a));
    sizes.dedup();
    sizes.truncate(3);
    sizes
}

fn is_heading(paragraph: &Paragraph, body: f32) -> bool {
    paragraph.size >= body * 1.15 && paragraph.lines <= 3 && paragraph.text().chars().count() <= 160
}

fn styles(body: f32, headings: &[f32]) -> String {
    let named: String = (0..3)
        .map(|index| {
            let size = headings.get(index).copied().unwrap_or(body * 1.15);
            format!(
                r#"<w:style w:type="paragraph" w:styleId="Heading{0}"><w:name w:val="heading {0}"/><w:basedOn w:val="Normal"/><w:next w:val="Normal"/><w:qFormat/><w:pPr><w:keepNext/><w:outlineLvl w:val="{index}"/></w:pPr><w:rPr><w:sz w:val="{1}"/></w:rPr></w:style>"#,
                index + 1,
                half_points(size)
            )
        })
        .collect();
    format!(
        r#"<w:styles xmlns:w="http://schemas.openxmlformats.org/wordprocessingml/2006/main"><w:docDefaults><w:rPrDefault><w:rPr><w:rFonts w:ascii="Calibri" w:hAnsi="Calibri" w:cs="Calibri"/><w:sz w:val="{}"/></w:rPr></w:rPrDefault><w:pPrDefault><w:pPr><w:spacing w:before="0" w:after="0" w:line="240" w:lineRule="auto"/></w:pPr></w:pPrDefault></w:docDefaults><w:style w:type="paragraph" w:default="1" w:styleId="Normal"><w:name w:val="Normal"/><w:qFormat/></w:style>{named}</w:styles>"#,
        half_points(body)
    )
}

fn half_points(size: f32) -> i32 {
    (size * 2.0).round().clamp(2.0, 3276.0) as i32
}

fn runs(spans: &[Span]) -> String {
    let mut xml = String::new();
    for span in spans {
        let style = &span.style;
        let font = escape(&style.font);
        let mut properties =
            format!(r#"<w:rFonts w:ascii="{font}" w:hAnsi="{font}" w:cs="{font}"/>"#);
        if style.bold {
            properties.push_str("<w:b/>");
        }
        if style.italic {
            properties.push_str("<w:i/>");
        }
        properties.push_str(&format!(
            r#"<w:color w:val="{}"/><w:sz w:val="{}"/>"#,
            readable(&style.color),
            half_points(style.size)
        ));
        let text: Vec<_> = span
            .text
            .split('\t')
            .map(|part| format!(r#"<w:t xml:space="preserve">{}</w:t>"#, escape(part)))
            .collect();
        xml.push_str(&format!(
            "<w:r><w:rPr>{properties}</w:rPr>{}</w:r>",
            text.join("<w:tab/>")
        ));
    }
    xml
}

/// Teks terang aslinya berada di atas latar berwarna yang tidak ikut ke Word.
fn readable(color: &str) -> &str {
    let channel = |at: usize| {
        color
            .get(at..at + 2)
            .and_then(|hex| u32::from_str_radix(hex, 16).ok())
            .unwrap_or(0)
    };
    let brightness = channel(0) * 30 + channel(2) * 59 + channel(4) * 11;
    if brightness > 215 * 100 {
        "auto"
    } else {
        color
    }
}

struct Writer<'a> {
    xml: String,
    headings: &'a [f32],
    sheet: &'a Sheet,
    break_before: bool,
    /// Tepi bawah elemen sebelumnya, untuk mempertahankan jarak vertikal.
    bottom: f32,
}

impl Writer<'_> {
    fn spacing(&mut self, area: Rect) -> String {
        let gap = (area.y0 - self.bottom).clamp(0.0, 60.0);
        self.bottom = area.y1;
        let page_break = if std::mem::take(&mut self.break_before) {
            "<w:pageBreakBefore/>"
        } else {
            ""
        };
        format!(r#"{page_break}<w:spacing w:before="{}"/>"#, twips(gap))
    }

    fn empty(&mut self) {
        self.break_before = false;
        self.xml
            .push_str("<w:p><w:pPr><w:pageBreakBefore/></w:pPr></w:p>");
    }

    fn paragraph(&mut self, paragraph: &Paragraph) {
        let level = self
            .headings
            .iter()
            .position(|size| (paragraph.size - size).abs() < 0.3)
            .filter(|_| paragraph.lines <= 3 && paragraph.text().chars().count() <= 160);
        let style = level.map_or_else(String::new, |level| {
            format!(r#"<w:pStyle w:val="Heading{}"/>"#, level + 1)
        });
        let spacing = self.spacing(paragraph.area);
        let indent = if paragraph.indent > 0.0 {
            format!(r#"<w:ind w:left="{}"/>"#, twips(paragraph.indent))
        } else {
            String::new()
        };
        let align = match paragraph.align {
            Align::Left => "",
            Align::Center => r#"<w:jc w:val="center"/>"#,
            Align::Right => r#"<w:jc w:val="right"/>"#,
        };
        self.xml.push_str(&format!(
            "<w:p><w:pPr>{style}{spacing}{indent}{align}</w:pPr>{}</w:p>",
            runs(&paragraph.spans)
        ));
    }

    fn picture(&mut self, area: Rect, relation: usize) {
        let spacing = self.spacing(area);
        let room = self.sheet.width - self.sheet.content.x0.max(18.0) * 2.0;
        let scale = (room.max(72.0) / area.width()).min(1.0);
        let emu = |points: f32| (points * scale * EMU_PER_POINT).max(1.0) as i64;
        let (width, height) = (emu(area.width()), emu(area.height()));
        self.xml.push_str(&format!(
            r#"<w:p><w:pPr>{spacing}<w:ind w:left="{indent}"/></w:pPr><w:r><w:drawing><wp:inline distT="0" distB="0" distL="0" distR="0"><wp:extent cx="{width}" cy="{height}"/><wp:docPr id="{relation}" name="Gambar {relation}"/><a:graphic><a:graphicData uri="http://schemas.openxmlformats.org/drawingml/2006/picture"><pic:pic><pic:nvPicPr><pic:cNvPr id="{relation}" name="Gambar {relation}"/><pic:cNvPicPr/></pic:nvPicPr><pic:blipFill><a:blip r:embed="rId{relation}"/><a:stretch><a:fillRect/></a:stretch></pic:blipFill><pic:spPr><a:xfrm><a:off x="0" y="0"/><a:ext cx="{width}" cy="{height}"/></a:xfrm><a:prstGeom prst="rect"><a:avLst/></a:prstGeom></pic:spPr></pic:pic></a:graphicData></a:graphic></wp:inline></w:drawing></w:r></w:p>"#,
            indent = twips((area.x0 - self.sheet.content.x0).max(0.0)),
        ));
    }

    fn table(&mut self, table: &Table) {
        // Word butuh paragraf di antara dua tabel; sekaligus menampung jarak dan ganti halaman.
        let spacing = self.spacing(table.area);
        self.xml.push_str(&format!(
            r#"<w:p><w:pPr>{spacing}<w:rPr><w:sz w:val="2"/></w:rPr></w:pPr></w:p>"#
        ));
        let line = if table.bordered { "single" } else { "nil" };
        let borders: String = ["top", "left", "bottom", "right", "insideH", "insideV"]
            .map(|side| {
                format!(r#"<w:{side} w:val="{line}" w:sz="4" w:space="0" w:color="auto"/>"#)
            })
            .concat();
        let total: f32 = table.columns.iter().sum();
        let grid: String = table
            .columns
            .iter()
            .map(|width| format!(r#"<w:gridCol w:w="{}"/>"#, twips(*width)))
            .collect();
        self.xml.push_str(&format!(
            r#"<w:tbl><w:tblPr><w:tblW w:w="{}" w:type="dxa"/><w:tblInd w:w="{}" w:type="dxa"/><w:tblBorders>{borders}</w:tblBorders><w:tblLayout w:type="fixed"/><w:tblCellMar><w:left w:w="60" w:type="dxa"/><w:right w:w="60" w:type="dxa"/></w:tblCellMar></w:tblPr><w:tblGrid>{grid}</w:tblGrid>"#,
            twips(total),
            twips((table.area.x0 - self.sheet.content.x0).max(0.0)),
        ));
        for row in 0..table.rows.len() {
            self.xml.push_str(&format!(
                r#"<w:tr><w:trPr><w:trHeight w:val="{}"/></w:trPr>"#,
                twips(table.rows[row])
            ));
            let mut column = 0;
            while column < table.columns.len() {
                let Some(cell) = table.cells.iter().find(|cell| {
                    cell.column == column && cell.row <= row && row < cell.row + cell.rows
                }) else {
                    column += 1;
                    continue;
                };
                let width: f32 = table.columns[column..column + cell.columns].iter().sum();
                let merge = match (cell.rows, cell.row == row) {
                    (1, _) => "",
                    (_, true) => r#"<w:vMerge w:val="restart"/>"#,
                    (_, false) => "<w:vMerge/>",
                };
                let content: String = if cell.row == row && !cell.lines.is_empty() {
                    cell.lines
                        .iter()
                        .map(|line| format!("<w:p>{}</w:p>", runs(&line.spans)))
                        .collect()
                } else {
                    "<w:p/>".into()
                };
                self.xml.push_str(&format!(
                    r#"<w:tc><w:tcPr><w:tcW w:w="{}" w:type="dxa"/><w:gridSpan w:val="{}"/>{merge}</w:tcPr>{content}</w:tc>"#,
                    twips(width),
                    cell.columns
                ));
                column += cell.columns;
            }
            self.xml.push_str("</w:tr>");
        }
        self.xml.push_str(
            r#"</w:tbl><w:p><w:pPr><w:spacing w:line="20" w:lineRule="exact"/></w:pPr></w:p>"#,
        );
    }
}
