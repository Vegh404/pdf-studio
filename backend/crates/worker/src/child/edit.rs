//! Menggambar objek editor ke PDF: teks, gambar, kotak, dan goresan.

use std::{
    collections::{BTreeMap, HashMap},
    ffi::OsString,
    fmt::Write,
    path::Path,
};

use lopdf::{Dictionary, Document, Object, ObjectId, Stream, dictionary};
use pdf_studio_core::{
    fonts::{self, FIRST_BASELINE, Font, FontFamily, LINE_HEIGHT},
    processing::edit::{Area, Color, EditObject, PageEdit},
};
use subsetter::GlyphRemapper;
use ttf_parser::Face;

use super::{
    Refusal, Result, pictures,
    stamp::{self, Matrix, View},
};

/// `<input> <editan.json> <output> [<id gambar> <file gambar>]...`
pub fn run(args: &[OsString]) -> Result<()> {
    let [input, edits, output, images @ ..] = args else {
        return Err("argumen tidak lengkap".into());
    };
    let pages: Vec<PageEdit> = serde_json::from_slice(&std::fs::read(edits)?)?;
    let mut document = Document::load(input)?;
    let mut assets = Assets::new(images)?;
    let ids = document.get_pages();
    for edit in pages.iter().filter(|page| page.draws()) {
        let page = *ids.get(&edit.page).ok_or("halaman tidak ada")?;
        apply(&mut document, page, edit, &mut assets)?;
    }
    for (_, font) in assets.fonts {
        font.embed(&mut document)?;
    }
    document.save(Path::new(output))?;
    Ok(())
}

fn apply(
    document: &mut Document,
    page: ObjectId,
    edit: &PageEdit,
    assets: &mut Assets,
) -> Result<()> {
    let view = View::of(document, page);
    if !edit.objects.is_empty() {
        stamp::flatten_annotations(document, page)?;
        let mut layer = Layer::default();
        for object in &edit.objects {
            layer.draw(document, object, assets)?;
        }
        let resources = layer.resources();
        let area = [0.0, 0.0, view.width, view.height];
        let content = layer.content.into_bytes();
        stamp::attach(document, page, area, view.matrix, resources, content)?;
    }
    if let Some(area) = edit.crop {
        let area = clamp(area, view).ok_or("area crop di luar halaman")?;
        let area = view
            .matrix
            .bounds(area)
            .map(|side| Object::Real(side.into()))
            .to_vec();
        document.get_dictionary_mut(page)?.set("CropBox", area);
    }
    Ok(())
}

fn clamp(area: Area, view: View) -> Option<[f32; 4]> {
    let (x0, y0) = (area.x.max(0.0), area.y.max(0.0));
    let x1 = (area.x + area.width).min(view.width);
    let y1 = (area.y + area.height).min(view.height);
    (x1 - x0 >= 1.0 && y1 - y0 >= 1.0).then_some([x0, y0, x1, y1])
}

/// Font dan gambar yang dipakai bersama oleh semua halaman.
struct Assets {
    files: HashMap<String, OsString>,
    images: HashMap<String, ObjectId>,
    fonts: BTreeMap<&'static str, UsedFont>,
}

impl Assets {
    fn new(arguments: &[OsString]) -> Result<Self> {
        let mut files = HashMap::new();
        for pair in arguments.chunks(2) {
            let [id, path] = pair else {
                return Err("argumen gambar tidak lengkap".into());
            };
            files.insert(id.to_str().ok_or("id gambar")?.to_owned(), path.clone());
        }
        Ok(Self {
            files,
            images: HashMap::new(),
            fonts: BTreeMap::new(),
        })
    }

    fn image(&mut self, document: &mut Document, id: String) -> Result<ObjectId> {
        if let Some(image) = self.images.get(&id) {
            return Ok(*image);
        }
        let path = self.files.get(&id).ok_or("gambar tidak ada")?;
        let image = pictures::embed(document, std::fs::read(path)?)?;
        self.images.insert(id, image);
        Ok(image)
    }

    fn font(
        &mut self,
        document: &mut Document,
        family: FontFamily,
        bold: bool,
    ) -> Result<&mut UsedFont> {
        let font = fonts::font(family, bold);
        if !self.fonts.contains_key(font.id) {
            let used = UsedFont::new(font, document.new_object_id())?;
            self.fonts.insert(font.id, used);
        }
        self.fonts.get_mut(font.id).ok_or_else(|| "font".into())
    }
}

/// Isi lapisan untuk satu halaman, dalam ruang tampilan.
#[derive(Default)]
struct Layer {
    content: String,
    fonts: Dictionary,
    images: Dictionary,
    states: Dictionary,
}

impl Layer {
    fn resources(&self) -> Dictionary {
        dictionary! {
            "Font" => self.fonts.clone(),
            "XObject" => self.images.clone(),
            "ExtGState" => self.states.clone(),
        }
    }

    fn draw(
        &mut self,
        document: &mut Document,
        object: &EditObject,
        assets: &mut Assets,
    ) -> Result<()> {
        self.content.push_str("q\n");
        match object {
            EditObject::Text {
                x,
                y,
                angle,
                text,
                size,
                font,
                bold,
                color,
                opacity,
            } => {
                self.paint(*opacity, false, *color)?;
                self.place(*x, *y, *angle);
                let font = assets.font(document, *font, *bold)?;
                self.fonts.set(font.font.id, font.id);
                writeln!(self.content, "BT\n/{} {size} Tf", font.font.id)?;
                for (line, number) in text.lines().zip(0_u16..) {
                    let glyphs = font.encode(line)?;
                    let baseline = size * (FIRST_BASELINE + LINE_HEIGHT * f32::from(number));
                    // Sumbu y dibalik lagi supaya hurufnya tidak terbalik.
                    writeln!(self.content, "1 0 0 -1 0 {baseline:.4} Tm <{glyphs}> Tj")?;
                }
                self.content.push_str("ET\n");
            }
            EditObject::Image {
                x,
                y,
                angle,
                width,
                height,
                file_id,
                opacity,
            } => {
                self.state(*opacity, false)?;
                self.place(*x, *y, *angle);
                let id = file_id.simple().to_string();
                let image = assets.image(document, id.clone())?;
                let name = format!("I{id}");
                self.images.set(name.as_bytes(), image);
                writeln!(
                    self.content,
                    "{width:.4} 0 0 {:.4} 0 {height:.4} cm /{name} Do",
                    -height
                )?;
            }
            EditObject::Rect {
                x,
                y,
                width,
                height,
                color,
                opacity,
                multiply,
            } => {
                self.paint(*opacity, *multiply, *color)?;
                writeln!(self.content, "{x:.4} {y:.4} {width:.4} {height:.4} re f")?;
            }
            EditObject::Ink {
                strokes,
                width,
                color,
                opacity,
            } => {
                self.paint(*opacity, false, *color)?;
                writeln!(self.content, "1 J 1 j {width:.4} w")?;
                for stroke in strokes {
                    let Some(([x, y], rest)) = stroke.split_first() else {
                        continue;
                    };
                    write!(self.content, "{x:.3} {y:.3} m ")?;
                    if rest.is_empty() {
                        // Ketukan tunggal tetap terlihat sebagai titik.
                        write!(self.content, "{:.3} {y:.3} l ", x + 0.01)?;
                    }
                    for [x, y] in rest {
                        write!(self.content, "{x:.3} {y:.3} l ")?;
                    }
                }
                // Digambar sekaligus supaya goresan transparan tidak menebal di persilangan.
                self.content.push_str("S\n");
            }
        }
        self.content.push_str("Q\n");
        Ok(())
    }

    fn place(&mut self, x: f32, y: f32, angle: f32) {
        let matrix = Matrix::rotate(angle).then(Matrix::translate(x, y));
        self.content.push_str(&matrix.operator());
    }

    fn paint(&mut self, opacity: f32, multiply: bool, color: Color) -> Result<()> {
        self.state(opacity, multiply)?;
        let [r, g, b] = color.0.map(|channel| f32::from(channel) / 255.0);
        writeln!(
            self.content,
            "{r:.4} {g:.4} {b:.4} rg {r:.4} {g:.4} {b:.4} RG"
        )?;
        Ok(())
    }

    fn state(&mut self, opacity: f32, multiply: bool) -> Result<()> {
        let percent = (opacity * 100.0).round() as i64;
        let mode = if multiply { "Multiply" } else { "Normal" };
        let name = format!("G{percent}{mode}");
        let alpha = percent as f32 / 100.0;
        self.states.set(
            name.as_bytes(),
            dictionary! { "Type" => "ExtGState", "ca" => alpha, "CA" => alpha, "BM" => mode },
        );
        writeln!(self.content, "/{name} gs")?;
        Ok(())
    }
}

/// Font yang hanya membawa huruf yang dipakai.
struct UsedFont {
    font: &'static Font,
    id: ObjectId,
    face: Face<'static>,
    glyphs: GlyphRemapper,
    /// Huruf dan lebar (per 1000 em) untuk setiap glyph hasil.
    used: BTreeMap<u16, (char, f32)>,
}

impl UsedFont {
    fn new(font: &'static Font, id: ObjectId) -> Result<Self> {
        Ok(Self {
            font,
            id,
            face: Face::parse(font.data, 0)?,
            glyphs: GlyphRemapper::new(),
            used: BTreeMap::new(),
        })
    }

    fn encode(&mut self, line: &str) -> Result<String> {
        let mut encoded = String::new();
        for c in line.chars() {
            let glyph = supported(c)
                .then(|| self.face.glyph_index(c))
                .flatten()
                .ok_or(Refusal::UnsupportedText)?;
            let advance = self.face.glyph_hor_advance(glyph).unwrap_or(0);
            let width = f32::from(advance) * 1000.0 / f32::from(self.face.units_per_em());
            let new = self.glyphs.remap(glyph.0);
            self.used.entry(new).or_insert((c, width));
            write!(encoded, "{new:04X}")?;
        }
        Ok(encoded)
    }

    fn embed(self, document: &mut Document) -> Result<()> {
        let data = subsetter::subset(self.font.data, 0, &self.glyphs)
            .map_err(|error| format!("subset: {error:?}"))?;
        let length = data.len() as i64;
        let mut file = Stream::new(dictionary! { "Length1" => length }, data);
        file.compress()?;
        let file = document.add_object(file);
        let em = f32::from(self.face.units_per_em());
        let scaled = |value: i16| f32::from(value) * 1000.0 / em;
        let bounds = self.face.global_bounding_box();
        let name = format!("PDFSTD+{}", self.font.postscript_name);
        let descriptor = document.add_object(dictionary! {
            "Type" => "FontDescriptor",
            "FontName" => Object::Name(name.clone().into_bytes()),
            "Flags" => 4,
            "FontBBox" => [bounds.x_min, bounds.y_min, bounds.x_max, bounds.y_max]
                .map(|side| Object::Real(scaled(side).into())).to_vec(),
            "ItalicAngle" => 0,
            "Ascent" => scaled(self.face.ascender()),
            "Descent" => scaled(self.face.descender()),
            "CapHeight" => scaled(self.face.capital_height().unwrap_or(1409)),
            "StemV" => 80,
            "FontFile2" => file,
        });
        let widths: Vec<Object> = self
            .used
            .iter()
            .flat_map(|(glyph, (_, width))| {
                [
                    Object::Integer(i64::from(*glyph)),
                    vec![Object::Real((*width).into())].into(),
                ]
            })
            .collect();
        let descendant = document.add_object(dictionary! {
            "Type" => "Font", "Subtype" => "CIDFontType2",
            "BaseFont" => Object::Name(name.clone().into_bytes()),
            "CIDSystemInfo" => dictionary! {
                "Registry" => Object::string_literal("Adobe"),
                "Ordering" => Object::string_literal("Identity"),
                "Supplement" => 0,
            },
            "FontDescriptor" => descriptor,
            "DW" => 1000,
            "W" => widths,
            "CIDToGIDMap" => "Identity",
        });
        let mut unicode = Stream::new(dictionary! {}, self.unicode_map()?.into_bytes());
        unicode.compress()?;
        let unicode = document.add_object(unicode);
        document.set_object(
            self.id,
            dictionary! {
                "Type" => "Font", "Subtype" => "Type0",
                "BaseFont" => Object::Name(name.into_bytes()),
                "Encoding" => "Identity-H",
                "DescendantFonts" => vec![descendant.into()],
                "ToUnicode" => unicode,
            },
        );
        Ok(())
    }

    /// Supaya teks yang ditambahkan bisa dicari dan disalin.
    fn unicode_map(&self) -> Result<String> {
        let mut map = String::from(
            "/CIDInit /ProcSet findresource begin\n12 dict begin\nbegincmap\n\
             /CMapName /Adobe-Identity-UCS def\n/CMapType 2 def\n\
             1 begincodespacerange\n<0000> <FFFF>\nendcodespacerange\n",
        );
        let entries: Vec<_> = self.used.iter().collect();
        for group in entries.chunks(100) {
            writeln!(map, "{} beginbfchar", group.len())?;
            for (glyph, (c, _)) in group {
                write!(map, "<{glyph:04X}> <")?;
                for unit in c.encode_utf16(&mut [0; 2]) {
                    write!(map, "{unit:04X}")?;
                }
                map.push_str(">\n");
            }
            map.push_str("endbfchar\n");
        }
        map.push_str("endcmap\nend\nend\n");
        Ok(map)
    }
}

/// Aksara yang ditulis dari kanan ke kiri butuh penyusunan huruf yang tidak dilakukan di sini.
/// Editor di frontend menolak rentang yang sama.
fn supported(c: char) -> bool {
    !matches!(c, '\u{590}'..='\u{8ff}' | '\u{fb1d}'..='\u{fdff}' | '\u{fe70}'..='\u{feff}')
}
