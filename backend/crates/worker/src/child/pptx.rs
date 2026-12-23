//! Menulis PPTX: satu slide per halaman, dengan kotak teks, tabel, dan gambar pada posisinya.

use std::path::Path;

use super::{
    Result,
    layout::{Align, Block, Page, Paragraph, Rect, Span, Table, analyse},
    ooxml::{self, Package, escape},
};

const TYPE: &str = "application/vnd.openxmlformats-officedocument.presentationml";
const NAMESPACES: &str = r#"xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main" xmlns:r="http://schemas.openxmlformats.org/officeDocument/2006/relationships" xmlns:p="http://schemas.openxmlformats.org/presentationml/2006/main""#;
const EMPTY_TREE: &str = r#"<p:nvGrpSpPr><p:cNvPr id="1" name=""/><p:cNvGrpSpPr/><p:nvPr/></p:nvGrpSpPr><p:grpSpPr><a:xfrm><a:off x="0" y="0"/><a:ext cx="0" cy="0"/><a:chOff x="0" y="0"/><a:chExt cx="0" cy="0"/></a:xfrm></p:grpSpPr>"#;
const EMU_PER_POINT: f32 = 12_700.0;
/// Batas ukuran slide PowerPoint: 1 sampai 56 inci.
const SLIDE_POINTS: (f32, f32) = (72.0, 4032.0);

pub fn write(pages: Vec<Page>, output: &Path) -> Result<()> {
    let clamp = |side: f32| side.clamp(SLIDE_POINTS.0, SLIDE_POINTS.1);
    let (width, height) = pages.first().map_or((720.0, 540.0), |page| {
        (clamp(page.width), clamp(page.height))
    });
    let count = pages.len();
    let mut package = Package::create(output)?;

    for (page, number) in pages.into_iter().zip(1..) {
        let mut slide = Slide::new(&page, width, height);
        let mut links = vec![("slideLayout", "../slideLayouts/slideLayout1.xml".to_owned())];
        for fill in &page.fills {
            slide.rectangle(fill.area, &fill.color);
        }
        let blocks = analyse(page);
        // Gambar diletakkan di belakang teks.
        let (pictures, others): (Vec<_>, Vec<_>) = blocks
            .into_iter()
            .partition(|block| matches!(block, Block::Picture(_)));
        for block in pictures.iter().chain(&others) {
            match block {
                Block::Picture(picture) => {
                    let name = package.picture("ppt/media", &picture.image)?;
                    links.push(("image", format!("../media/{name}")));
                    slide.picture(picture.area, links.len());
                }
                Block::Paragraph(paragraph) => slide.text(paragraph),
                Block::Table(table) => slide.table(table),
            }
        }
        package.part(
            &format!("ppt/slides/slide{number}.xml"),
            &format!("{TYPE}.slide+xml"),
            &format!(
                r#"<p:sld {NAMESPACES}><p:cSld><p:spTree>{EMPTY_TREE}{}</p:spTree></p:cSld><p:clrMapOvr><a:masterClrMapping/></p:clrMapOvr></p:sld>"#,
                slide.xml
            ),
        )?;
        package.raw(
            &format!("ppt/slides/_rels/slide{number}.xml.rels"),
            ooxml::relations(&links).as_bytes(),
        )?;
    }
    write_frame(&mut package, count, width, height)?;
    package.finish()?;
    ooxml::verify(output, "ppt/presentation.xml")
}

/// Bagian tetap yang wajib ada di setiap presentasi.
fn write_frame(package: &mut Package, slides: usize, width: f32, height: f32) -> Result<()> {
    let ids: String = (0..slides)
        .map(|index| format!(r#"<p:sldId id="{}" r:id="rId{}"/>"#, 256 + index, index + 3))
        .collect();
    package.part(
        "ppt/presentation.xml",
        &format!("{TYPE}.presentation.main+xml"),
        &format!(
            r#"<p:presentation {NAMESPACES}><p:sldMasterIdLst><p:sldMasterId id="2147483648" r:id="rId1"/></p:sldMasterIdLst><p:sldIdLst>{ids}</p:sldIdLst><p:sldSz cx="{}" cy="{}"/><p:notesSz cx="6858000" cy="9144000"/></p:presentation>"#,
            emu(width),
            emu(height)
        ),
    )?;
    let mut links = vec![
        ("slideMaster", "slideMasters/slideMaster1.xml".to_owned()),
        ("theme", "theme/theme1.xml".to_owned()),
    ];
    links.extend((1..=slides).map(|number| ("slide", format!("slides/slide{number}.xml"))));
    package.raw(
        "ppt/_rels/presentation.xml.rels",
        ooxml::relations(&links).as_bytes(),
    )?;
    package.part(
        "ppt/slideMasters/slideMaster1.xml",
        &format!("{TYPE}.slideMaster+xml"),
        &format!(
            r#"<p:sldMaster {NAMESPACES}><p:cSld><p:bg><p:bgPr><a:solidFill><a:srgbClr val="FFFFFF"/></a:solidFill><a:effectLst/></p:bgPr></p:bg><p:spTree>{EMPTY_TREE}</p:spTree></p:cSld><p:clrMap bg1="lt1" tx1="dk1" bg2="lt2" tx2="dk2" accent1="accent1" accent2="accent2" accent3="accent3" accent4="accent4" accent5="accent5" accent6="accent6" hlink="hlink" folHlink="folHlink"/><p:sldLayoutIdLst><p:sldLayoutId id="2147483649" r:id="rId1"/></p:sldLayoutIdLst></p:sldMaster>"#
        ),
    )?;
    package.raw(
        "ppt/slideMasters/_rels/slideMaster1.xml.rels",
        ooxml::relations(&[
            ("slideLayout", "../slideLayouts/slideLayout1.xml"),
            ("theme", "../theme/theme1.xml"),
        ])
        .as_bytes(),
    )?;
    package.part(
        "ppt/slideLayouts/slideLayout1.xml",
        &format!("{TYPE}.slideLayout+xml"),
        &format!(
            r#"<p:sldLayout {NAMESPACES} type="blank"><p:cSld name="Kosong"><p:spTree>{EMPTY_TREE}</p:spTree></p:cSld><p:clrMapOvr><a:masterClrMapping/></p:clrMapOvr></p:sldLayout>"#
        ),
    )?;
    package.raw(
        "ppt/slideLayouts/_rels/slideLayout1.xml.rels",
        ooxml::relations(&[("slideMaster", "../slideMasters/slideMaster1.xml")]).as_bytes(),
    )?;
    package.part(
        "ppt/theme/theme1.xml",
        "application/vnd.openxmlformats-officedocument.theme+xml",
        &theme(),
    )?;
    package.raw(
        "_rels/.rels",
        ooxml::relations(&[("officeDocument", "ppt/presentation.xml")]).as_bytes(),
    )
}

fn theme() -> String {
    let colors: String = [
        ("dk1", "000000"),
        ("lt1", "FFFFFF"),
        ("dk2", "1F2A44"),
        ("lt2", "EEF1F8"),
        ("accent1", "2446E8"),
        ("accent2", "D43A2A"),
        ("accent3", "0B7D5B"),
        ("accent4", "A35A00"),
        ("accent5", "A02C86"),
        ("accent6", "1F5FD6"),
        ("hlink", "2446E8"),
        ("folHlink", "A02C86"),
    ]
    .map(|(name, value)| format!(r#"<a:{name}><a:srgbClr val="{value}"/></a:{name}>"#))
    .concat();
    let fill = r#"<a:solidFill><a:schemeClr val="phClr"/></a:solidFill>"#;
    let line = format!(r#"<a:ln w="6350">{fill}</a:ln>"#);
    let effect = "<a:effectStyle><a:effectLst/></a:effectStyle>";
    let font = r#"<a:latin typeface="Calibri"/><a:ea typeface=""/><a:cs typeface=""/>"#;
    format!(
        r#"<a:theme xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main" name="PDF Studio"><a:themeElements><a:clrScheme name="PDF Studio">{colors}</a:clrScheme><a:fontScheme name="PDF Studio"><a:majorFont>{font}</a:majorFont><a:minorFont>{font}</a:minorFont></a:fontScheme><a:fmtScheme name="PDF Studio"><a:fillStyleLst>{}</a:fillStyleLst><a:lnStyleLst>{}</a:lnStyleLst><a:effectStyleLst>{}</a:effectStyleLst><a:bgFillStyleLst>{}</a:bgFillStyleLst></a:fmtScheme></a:themeElements></a:theme>"#,
        fill.repeat(3),
        line.repeat(3),
        effect.repeat(3),
        fill.repeat(3)
    )
}

fn emu(points: f32) -> i64 {
    (points * EMU_PER_POINT).round() as i64
}

struct Slide {
    xml: String,
    next_id: usize,
    /// Halaman dengan ukuran lain diperkecil dan dipusatkan di slide.
    scale: f32,
    offset: (f32, f32),
}

impl Slide {
    fn new(page: &Page, width: f32, height: f32) -> Self {
        let scale = (width / page.width).min(height / page.height);
        Self {
            xml: String::new(),
            next_id: 2,
            scale,
            offset: (
                (width - page.width * scale) / 2.0,
                (height - page.height * scale) / 2.0,
            ),
        }
    }

    fn id(&mut self) -> usize {
        self.next_id += 1;
        self.next_id - 1
    }

    fn frame(&self, area: Rect, tag: &str) -> String {
        format!(
            r#"<{tag}:xfrm><a:off x="{}" y="{}"/><a:ext cx="{}" cy="{}"/></{tag}:xfrm>"#,
            emu(area.x0 * self.scale + self.offset.0),
            emu(area.y0 * self.scale + self.offset.1),
            emu(area.width() * self.scale).max(1),
            emu(area.height() * self.scale).max(1)
        )
    }

    fn rectangle(&mut self, area: Rect, color: &str) {
        let (id, frame) = (self.id(), self.frame(area, "a"));
        self.xml.push_str(&format!(
            r#"<p:sp><p:nvSpPr><p:cNvPr id="{id}" name="Bidang {id}"/><p:cNvSpPr/><p:nvPr/></p:nvSpPr><p:spPr>{frame}<a:prstGeom prst="rect"><a:avLst/></a:prstGeom><a:solidFill><a:srgbClr val="{color}"/></a:solidFill><a:ln><a:noFill/></a:ln></p:spPr></p:sp>"#
        ));
    }

    fn picture(&mut self, area: Rect, relation: usize) {
        let (id, frame) = (self.id(), self.frame(area, "a"));
        self.xml.push_str(&format!(
            r#"<p:pic><p:nvPicPr><p:cNvPr id="{id}" name="Gambar {id}"/><p:cNvPicPr/><p:nvPr/></p:nvPicPr><p:blipFill><a:blip r:embed="rId{relation}"/><a:stretch><a:fillRect/></a:stretch></p:blipFill><p:spPr>{frame}<a:prstGeom prst="rect"><a:avLst/></a:prstGeom></p:spPr></p:pic>"#
        ));
    }

    fn runs(&self, spans: &[Span]) -> String {
        spans
            .iter()
            .map(|span| {
                let style = &span.style;
                let size = (style.size * self.scale * 100.0).round().clamp(100.0, 400_000.0) as i32;
                let flag = |on: bool, name: &str| {
                    if on { format!(r#" {name}="1""#) } else { String::new() }
                };
                format!(
                    r#"<a:r><a:rPr lang="id-ID" sz="{size}"{}{}><a:solidFill><a:srgbClr val="{}"/></a:solidFill><a:latin typeface="{}"/></a:rPr><a:t>{}</a:t></a:r>"#,
                    flag(style.bold, "b"),
                    flag(style.italic, "i"),
                    style.color,
                    escape(&style.font),
                    escape(&span.text)
                )
            })
            .collect()
    }

    fn text(&mut self, paragraph: &Paragraph) {
        let align = match paragraph.align {
            Align::Left => "l",
            Align::Center => "ctr",
            Align::Right => "r",
        };
        // Font pengganti sering sedikit lebih lebar, jadi kotaknya diberi kelonggaran.
        let mut area = paragraph.area;
        let slack = area.width() * 0.04 + 2.0;
        match paragraph.align {
            Align::Left => area.x1 += slack,
            Align::Right => area.x0 -= slack,
            Align::Center => {
                area.x0 -= slack / 2.0;
                area.x1 += slack / 2.0;
            }
        }
        let wrap = if paragraph.lines > 1 {
            "square"
        } else {
            "none"
        };
        let (id, frame, runs) = (
            self.id(),
            self.frame(area, "a"),
            self.runs(&paragraph.spans),
        );
        self.xml.push_str(&format!(
            r#"<p:sp><p:nvSpPr><p:cNvPr id="{id}" name="Teks {id}"/><p:cNvSpPr txBox="1"/><p:nvPr/></p:nvSpPr><p:spPr>{frame}<a:prstGeom prst="rect"><a:avLst/></a:prstGeom><a:noFill/></p:spPr><p:txBody><a:bodyPr wrap="{wrap}" lIns="0" tIns="0" rIns="0" bIns="0"><a:noAutofit/></a:bodyPr><a:lstStyle/><a:p><a:pPr algn="{align}"/>{runs}</a:p></p:txBody></p:sp>"#
        ));
    }

    fn table(&mut self, table: &Table) {
        let grid: String = table
            .columns
            .iter()
            .map(|width| format!(r#"<a:gridCol w="{}"/>"#, emu(width * self.scale)))
            .collect();
        let line = if table.bordered {
            r#"<a:solidFill><a:srgbClr val="808080"/></a:solidFill>"#
        } else {
            "<a:noFill/>"
        };
        let borders: String = ["lnL", "lnR", "lnT", "lnB"]
            .map(|side| format!(r#"<a:{side} w="6350">{line}</a:{side}>"#))
            .concat();
        let mut rows = String::new();
        for (row, height) in table.rows.iter().enumerate() {
            rows.push_str(&format!(r#"<a:tr h="{}">"#, emu(height * self.scale)));
            for column in 0..table.columns.len() {
                let cell = table.cells.iter().find(|cell| {
                    (cell.row..cell.row + cell.rows).contains(&row)
                        && (cell.column..cell.column + cell.columns).contains(&column)
                });
                let mut attributes = String::new();
                let mut content = String::new();
                if let Some(cell) = cell {
                    if (cell.row, cell.column) == (row, column) {
                        if cell.columns > 1 {
                            attributes.push_str(&format!(r#" gridSpan="{}""#, cell.columns));
                        }
                        if cell.rows > 1 {
                            attributes.push_str(&format!(r#" rowSpan="{}""#, cell.rows));
                        }
                        for line in &cell.lines {
                            content.push_str(&format!("<a:p>{}</a:p>", self.runs(&line.spans)));
                        }
                    } else {
                        if cell.column < column {
                            attributes.push_str(r#" hMerge="1""#);
                        }
                        if cell.row < row {
                            attributes.push_str(r#" vMerge="1""#);
                        }
                    }
                }
                if content.is_empty() {
                    content.push_str(r#"<a:p><a:endParaRPr lang="id-ID" sz="800"/></a:p>"#);
                }
                rows.push_str(&format!(
                    r#"<a:tc{attributes}><a:txBody><a:bodyPr/><a:lstStyle/>{content}</a:txBody><a:tcPr marL="38100" marR="38100" marT="12700" marB="12700">{borders}<a:noFill/></a:tcPr></a:tc>"#
                ));
            }
            rows.push_str("</a:tr>");
        }
        let (id, frame) = (self.id(), self.frame(table.area, "p"));
        self.xml.push_str(&format!(
            r#"<p:graphicFrame><p:nvGraphicFramePr><p:cNvPr id="{id}" name="Tabel {id}"/><p:cNvGraphicFramePr/><p:nvPr/></p:nvGraphicFramePr>{frame}<a:graphic><a:graphicData uri="http://schemas.openxmlformats.org/drawingml/2006/table"><a:tbl><a:tblPr/><a:tblGrid>{grid}</a:tblGrid>{rows}</a:tbl></a:graphicData></a:graphic></p:graphicFrame>"#
        ));
    }
}
