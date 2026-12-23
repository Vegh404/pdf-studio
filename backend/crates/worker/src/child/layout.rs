//! Menyusun ulang struktur dari posisi: huruf menjadi baris, tabel, dan paragraf.
//!
//! Semua koordinat dalam point dengan titik nol di kiri atas halaman.

use std::rc::Rc;

#[derive(Debug, Clone, PartialEq)]
pub struct Style {
    pub size: f32,
    pub bold: bool,
    pub italic: bool,
    pub font: Rc<str>,
    /// RRGGBB.
    pub color: Rc<str>,
}

#[derive(Debug, Clone)]
pub struct Glyph {
    pub text: char,
    pub x0: f32,
    pub x1: f32,
    pub base: f32,
    pub style: Style,
    /// Teks miring atau vertikal tidak ikut dianalisis sebagai baris biasa.
    pub turned: bool,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Rect {
    pub x0: f32,
    pub y0: f32,
    pub x1: f32,
    pub y1: f32,
}

impl Rect {
    pub fn width(&self) -> f32 {
        self.x1 - self.x0
    }

    pub fn height(&self) -> f32 {
        self.y1 - self.y0
    }

    fn center(&self) -> (f32, f32) {
        ((self.x0 + self.x1) / 2.0, (self.y0 + self.y1) / 2.0)
    }

    fn contains(&self, (x, y): (f32, f32)) -> bool {
        x >= self.x0 && x <= self.x1 && y >= self.y0 && y <= self.y1
    }

    fn union(self, other: Self) -> Self {
        Self {
            x0: self.x0.min(other.x0),
            y0: self.y0.min(other.y0),
            x1: self.x1.max(other.x1),
            y1: self.y1.max(other.y1),
        }
    }
}

/// Garis lurus: `at` adalah posisi tetapnya, `from..to` rentangnya.
#[derive(Debug, Clone, Copy)]
pub struct Rule {
    pub at: f32,
    pub from: f32,
    pub to: f32,
}

/// Gambar yang sudah dikodekan, siap disimpan di dokumen hasil.
pub struct Embedded {
    pub bytes: Vec<u8>,
    pub extension: &'static str,
}

pub struct Picture {
    pub area: Rect,
    pub image: Embedded,
}

pub struct Fill {
    pub area: Rect,
    pub color: String,
}

#[derive(Default)]
pub struct Page {
    pub width: f32,
    pub height: f32,
    pub glyphs: Vec<Glyph>,
    pub horizontal: Vec<Rule>,
    pub vertical: Vec<Rule>,
    pub pictures: Vec<Picture>,
    pub fills: Vec<Fill>,
}

impl Page {
    pub fn glyph_count(&self) -> usize {
        self.glyphs
            .iter()
            .filter(|glyph| !glyph.text.is_whitespace())
            .count()
    }
}

#[derive(Debug, Clone)]
pub struct Span {
    pub text: String,
    pub style: Style,
}

/// Potongan teks pada satu baris tanpa celah lebar di dalamnya.
#[derive(Debug, Clone)]
pub struct Chunk {
    pub area: Rect,
    pub base: f32,
    pub size: f32,
    pub spans: Vec<Span>,
    turned: bool,
}

impl Chunk {
    pub fn text(&self) -> String {
        self.spans.iter().map(|span| span.text.as_str()).collect()
    }

    fn append(&mut self, separator: &str, other: Self) {
        self.area = self.area.union(other.area);
        push_text(&mut self.spans, separator);
        for span in other.spans {
            push_span(&mut self.spans, span);
        }
    }
}

fn push_text(spans: &mut [Span], text: &str) {
    if let Some(last) = spans.last_mut() {
        last.text.push_str(text);
    }
}

fn push_span(spans: &mut Vec<Span>, span: Span) {
    match spans.last_mut() {
        Some(last) if last.style == span.style => last.text.push_str(&span.text),
        _ => spans.push(span),
    }
}

#[derive(Debug, Clone)]
pub struct Cell {
    pub row: usize,
    pub column: usize,
    pub rows: usize,
    pub columns: usize,
    pub lines: Vec<Chunk>,
}

impl Cell {
    /// Isi sel sebagai satu teks; baris yang terlipat digabung dengan spasi.
    pub fn text(&self) -> String {
        let lines: Vec<_> = self.lines.iter().map(Chunk::text).collect();
        lines.join(" ").trim().to_owned()
    }
}

#[derive(Debug, Clone)]
pub struct Table {
    pub area: Rect,
    pub columns: Vec<f32>,
    pub rows: Vec<f32>,
    pub cells: Vec<Cell>,
    pub bordered: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Align {
    Left,
    Center,
    Right,
}

#[derive(Debug, Clone)]
pub struct Paragraph {
    pub area: Rect,
    pub spans: Vec<Span>,
    pub size: f32,
    pub align: Align,
    pub indent: f32,
    pub lines: usize,
}

impl Paragraph {
    pub fn text(&self) -> String {
        self.spans.iter().map(|span| span.text.as_str()).collect()
    }
}

pub enum Block {
    Paragraph(Paragraph),
    Table(Table),
    Picture(Picture),
}

impl Block {
    pub fn area(&self) -> Rect {
        match self {
            Self::Paragraph(paragraph) => paragraph.area,
            Self::Table(table) => table.area,
            Self::Picture(picture) => picture.area,
        }
    }
}

/// Celah di atas ini (dalam kelipatan ukuran huruf) memisahkan dua kolom.
const COLUMN_GAP: f32 = 1.2;
const WORD_GAP: f32 = 0.18;
/// Toleransi pertemuan garis tabel.
const SNAP: f32 = 2.5;

/// Seluruh analisis satu halaman, dalam urutan baca.
pub fn analyse(page: Page) -> Vec<Block> {
    let width = page.width;
    let (tables, chunks) = find_tables(&page);
    let mut items: Vec<Item> = tables.into_iter().map(Item::Table).collect();
    items.extend(page.pictures.into_iter().map(Item::Picture));
    items.extend(chunks.into_iter().map(Item::Chunk));
    let mut blocks = Vec::new();
    for column in reading_order(items, width) {
        blocks.extend(join_paragraphs(column));
    }
    blocks
}

/// Tabel dan sisa teks yang bukan bagian tabel.
pub fn find_tables(page: &Page) -> (Vec<Table>, Vec<Chunk>) {
    let chunks = build_chunks(page);
    let (mut tables, rest) = ruled_tables(page, chunks);
    let (more, rest) = aligned_tables(rest);
    tables.extend(more);
    tables.sort_by(|a, b| a.area.y0.total_cmp(&b.area.y0));
    (tables, rest)
}

fn separated(page: &Page, left: f32, right: f32, y: f32) -> bool {
    page.vertical.iter().any(|rule| {
        rule.at >= left - 0.5 && rule.at <= right + 0.5 && rule.from <= y && rule.to >= y
    })
}

fn build_chunks(page: &Page) -> Vec<Chunk> {
    let mut chunks: Vec<Chunk> = Vec::new();
    let mut space = false;
    for glyph in &page.glyphs {
        if glyph.text.is_whitespace() {
            space = true;
            continue;
        }
        let size = glyph.style.size;
        let area = Rect {
            x0: glyph.x0,
            y0: glyph.base - size * 0.8,
            x1: glyph.x1.max(glyph.x0),
            y1: glyph.base + size * 0.22,
        };
        let span = Span {
            text: glyph.text.into(),
            style: glyph.style.clone(),
        };
        let continues = chunks.last().is_some_and(|last| {
            let gap = glyph.x0 - last.area.x1;
            let middle = glyph.base - size * 0.3;
            if glyph.turned || last.turned {
                return glyph.turned == last.turned && last.base_distance(glyph) < size * 3.0;
            }
            (last.base - glyph.base).abs() < last.size.max(size) * 0.35
                && gap > -size * 0.6
                && gap < size * COLUMN_GAP
                && !(gap > 0.0 && separated(page, last.area.x1, glyph.x0, middle))
        });
        match chunks.last_mut() {
            Some(last) if continues => {
                let gap = glyph.x0 - last.area.x1;
                if space || (!glyph.turned && gap > size * WORD_GAP) {
                    push_text(&mut last.spans, " ");
                }
                last.area = last.area.union(area);
                last.size = last.size.max(size);
                push_span(&mut last.spans, span);
            }
            _ => chunks.push(Chunk {
                area,
                base: glyph.base,
                size,
                spans: vec![span],
                turned: glyph.turned,
            }),
        }
        space = false;
    }
    join_fragments(page, chunks)
}

impl Chunk {
    fn base_distance(&self, glyph: &Glyph) -> f32 {
        let horizontal = (glyph.x0 - self.area.x1)
            .max(self.area.x0 - glyph.x1)
            .max(0.0);
        let vertical = (glyph.base - self.area.y1)
            .max(self.area.y0 - glyph.base)
            .max(0.0);
        horizontal.max(vertical)
    }
}

/// Sebagian PDF menulis satu baris dalam potongan yang tidak berurutan.
fn join_fragments(page: &Page, chunks: Vec<Chunk>) -> Vec<Chunk> {
    let mut joined: Vec<Chunk> = Vec::new();
    for row in into_rows(chunks) {
        let mut current: Option<Chunk> = None;
        for chunk in row {
            current = Some(match current.take() {
                Some(mut left) => {
                    let gap = chunk.area.x0 - left.area.x1;
                    let near =
                        gap > -left.size * 0.3 && gap < left.size.min(chunk.size) * COLUMN_GAP;
                    let middle = chunk.base - chunk.size * 0.3;
                    if near
                        && !left.turned
                        && !chunk.turned
                        && !separated(page, left.area.x1, chunk.area.x0, middle)
                    {
                        let space = if gap > left.size * WORD_GAP { " " } else { "" };
                        left.append(space, chunk);
                        left
                    } else {
                        joined.push(left);
                        chunk
                    }
                }
                None => chunk,
            });
        }
        joined.extend(current);
    }
    joined
}

/// Mengelompokkan potongan dengan garis dasar yang sama, terurut dari atas lalu dari kiri.
fn into_rows(mut chunks: Vec<Chunk>) -> Vec<Vec<Chunk>> {
    chunks.sort_by(|a, b| a.base.total_cmp(&b.base));
    let mut rows: Vec<Vec<Chunk>> = Vec::new();
    for chunk in chunks {
        match rows.last_mut() {
            Some(row) if (row[0].base - chunk.base).abs() < row[0].size.min(chunk.size) * 0.4 => {
                row.push(chunk);
            }
            _ => rows.push(vec![chunk]),
        }
    }
    for row in &mut rows {
        row.sort_by(|a, b| a.area.x0.total_cmp(&b.area.x0));
    }
    rows
}

/// Nilai unik setelah posisi yang berdekatan disatukan.
fn snapped(mut values: Vec<f32>) -> Vec<f32> {
    values.sort_by(f32::total_cmp);
    let mut unique: Vec<f32> = Vec::new();
    for value in values {
        if unique.last().is_none_or(|last| value - last > SNAP) {
            unique.push(value);
        }
    }
    unique
}

fn covered(rules: &[Rule], at: f32, point: f32) -> bool {
    rules
        .iter()
        .any(|rule| (rule.at - at).abs() <= SNAP && rule.from <= point && rule.to >= point)
}

/// Kelompok garis yang saling bersilangan. Setiap kelompok adalah calon tabel.
fn grids(page: &Page) -> Vec<(Vec<Rule>, Vec<Rule>)> {
    const LIMIT: usize = 4000;
    if page.horizontal.len() + page.vertical.len() > LIMIT {
        // Gambar teknik atau grafik, bukan tabel.
        return Vec::new();
    }
    let count = page.horizontal.len();
    let mut parent: Vec<usize> = (0..count + page.vertical.len()).collect();
    fn root(parent: &mut [usize], mut node: usize) -> usize {
        while parent[node] != node {
            parent[node] = parent[parent[node]];
            node = parent[node];
        }
        node
    }
    for (i, h) in page.horizontal.iter().enumerate() {
        for (j, v) in page.vertical.iter().enumerate() {
            let crosses = v.at >= h.from - SNAP
                && v.at <= h.to + SNAP
                && h.at >= v.from - SNAP
                && h.at <= v.to + SNAP;
            if crosses {
                let (a, b) = (root(&mut parent, i), root(&mut parent, count + j));
                parent[a] = b;
            }
        }
    }
    let mut groups: std::collections::BTreeMap<usize, (Vec<Rule>, Vec<Rule>)> = Default::default();
    for (i, rule) in page.horizontal.iter().enumerate() {
        groups
            .entry(root(&mut parent, i))
            .or_default()
            .0
            .push(*rule);
    }
    for (j, rule) in page.vertical.iter().enumerate() {
        let group = root(&mut parent, count + j);
        groups.entry(group).or_default().1.push(*rule);
    }
    groups.into_values().collect()
}

fn ruled_tables(page: &Page, mut chunks: Vec<Chunk>) -> (Vec<Table>, Vec<Chunk>) {
    let mut tables = Vec::new();
    for (horizontal, vertical) in grids(page) {
        let ys = snapped(horizontal.iter().map(|rule| rule.at).collect());
        let xs = snapped(vertical.iter().map(|rule| rule.at).collect());
        // Kotak tunggal hanyalah bingkai.
        if ys.len() < 2 || xs.len() < 2 || (ys.len() - 1) * (xs.len() - 1) < 2 {
            continue;
        }
        let mut cells = merged_cells(&xs, &ys, &horizontal, &vertical);
        let area = Rect {
            x0: xs[0],
            y0: ys[0],
            x1: xs[xs.len() - 1],
            y1: ys[ys.len() - 1],
        };
        let (inside, outside): (Vec<_>, Vec<_>) = chunks
            .into_iter()
            .partition(|chunk| area.contains(chunk.area.center()));
        for chunk in inside {
            let center = chunk.area.center();
            let home = cells.iter_mut().find(|cell| {
                let bounds = Rect {
                    x0: xs[cell.column],
                    y0: ys[cell.row],
                    x1: xs[cell.column + cell.columns],
                    y1: ys[cell.row + cell.rows],
                };
                bounds.contains(center)
            });
            if let Some(cell) = home {
                cell.lines.push(chunk);
            }
        }
        for cell in &mut cells {
            cell.lines = rows_to_lines(std::mem::take(&mut cell.lines));
        }
        chunks = outside;
        if cells.iter().filter(|cell| !cell.lines.is_empty()).count() < 2 {
            // Kisi grafik: teksnya dikembalikan sebagai teks biasa.
            chunks.extend(cells.into_iter().flat_map(|cell| cell.lines));
            continue;
        }
        tables.push(Table {
            area,
            columns: xs.windows(2).map(|pair| pair[1] - pair[0]).collect(),
            rows: ys.windows(2).map(|pair| pair[1] - pair[0]).collect(),
            cells,
            bordered: true,
        });
    }
    (tables, chunks)
}

fn rows_to_lines(chunks: Vec<Chunk>) -> Vec<Chunk> {
    into_rows(chunks)
        .into_iter()
        .filter_map(|row| {
            row.into_iter().reduce(|mut left, right| {
                left.append(" ", right);
                left
            })
        })
        .collect()
}

/// Sel digabung ketika garis pemisahnya tidak ada.
fn merged_cells(xs: &[f32], ys: &[f32], horizontal: &[Rule], vertical: &[Rule]) -> Vec<Cell> {
    let (rows, columns) = (ys.len() - 1, xs.len() - 1);
    let middle = |edges: &[f32], index: usize| (edges[index] + edges[index + 1]) / 2.0;
    let mut taken = vec![false; rows * columns];
    let mut cells = Vec::new();
    for row in 0..rows {
        for column in 0..columns {
            if taken[row * columns + column] {
                continue;
            }
            let mut wide = 1;
            while column + wide < columns
                && !taken[row * columns + column + wide]
                && !covered(vertical, xs[column + wide], middle(ys, row))
            {
                wide += 1;
            }
            let mut tall = 1;
            while row + tall < rows
                && (column..column + wide).all(|c| {
                    !taken[(row + tall) * columns + c]
                        && !covered(horizontal, ys[row + tall], middle(xs, c))
                })
                && (column + 1..column + wide)
                    .all(|c| !covered(vertical, xs[c], middle(ys, row + tall)))
            {
                tall += 1;
            }
            for r in row..row + tall {
                taken[r * columns + column..r * columns + column + wide].fill(true);
            }
            cells.push(Cell {
                row,
                column,
                rows: tall,
                columns: wide,
                lines: Vec::new(),
            });
        }
    }
    cells
}

/// Tabel tanpa garis: beberapa baris berurutan yang kolomnya sejajar.
fn aligned_tables(chunks: Vec<Chunk>) -> (Vec<Table>, Vec<Chunk>) {
    let (turned, chunks): (Vec<_>, Vec<_>) = chunks.into_iter().partition(|chunk| chunk.turned);
    let rows = into_rows(chunks);
    let mut tables = Vec::new();
    let mut rest = turned;
    let mut start = 0;
    while start < rows.len() {
        let length = run_length(&rows[start..]);
        let table = (length >= 2)
            .then(|| table_from(&rows[start..start + length]))
            .flatten();
        if let Some(table) = table {
            tables.push(table);
            start += length;
        } else {
            rest.extend(rows[start].iter().cloned());
            start += 1;
        }
    }
    (tables, rest)
}

fn run_length(rows: &[Vec<Chunk>]) -> usize {
    if rows[0].len() < 2 {
        return 0;
    }
    let mut last_multi = 1;
    for (index, pair) in rows.windows(2).enumerate() {
        let size = pair[0][0].size.max(pair[1][0].size);
        if pair[1][0].base - pair[0][0].base > size * 3.0 {
            break;
        }
        if pair[1].len() >= 2 {
            last_multi = index + 2;
        } else if index + 1 - last_multi >= 2 {
            // Lebih dari dua baris tunggal berturut-turut berarti tabelnya sudah selesai.
            break;
        }
    }
    // Sel terlipat di baris terakhir: teksnya rapat dan tidak dimulai di kolom pertama.
    let second_column = rows[0][1].area.x0;
    while let Some([row]) = rows.get(last_multi).map(Vec::as_slice)
        && row.base - rows[last_multi - 1][0].base < row.size * 1.6
        && row.area.x0 > second_column - row.size
    {
        last_multi += 1;
    }
    last_multi
}

fn table_from(rows: &[Vec<Chunk>]) -> Option<Table> {
    let full: Vec<_> = rows.iter().filter(|row| row.len() >= 2).collect();
    // Kolom adalah gabungan rentang horizontal teks yang saling tumpang tindih.
    let mut ranges: Vec<(f32, f32)> = full
        .iter()
        .flat_map(|row| row.iter().map(|chunk| (chunk.area.x0, chunk.area.x1)))
        .collect();
    ranges.sort_by(|a, b| a.0.total_cmp(&b.0));
    let mut columns: Vec<(f32, f32)> = Vec::new();
    for (from, to) in ranges {
        match columns.last_mut() {
            Some(last) if from <= last.1 => last.1 = last.1.max(to),
            _ => columns.push((from, to)),
        }
    }
    if columns.len() < 2 || full.len() < if columns.len() == 2 { 3 } else { 2 } {
        return None;
    }
    // Prosa dua kolom juga sejajar, tetapi potongan teksnya panjang.
    let lengths: Vec<usize> = full
        .iter()
        .flat_map(|row| row.iter().map(|chunk| chunk.text().chars().count()))
        .collect();
    let long = lengths.iter().filter(|length| **length > 35).count();
    if long * 10 > lengths.len() * 3 {
        return None;
    }
    let column_of = |chunk: &Chunk| {
        let (center, _) = chunk.area.center();
        let distance = |range: &(f32, f32)| (range.0 - center).max(center - range.1).max(0.0);
        (0..columns.len()).min_by(|a, b| distance(&columns[*a]).total_cmp(&distance(&columns[*b])))
    };

    let mut lines: Vec<Vec<Vec<Chunk>>> = Vec::new();
    let mut tops: Vec<f32> = Vec::new();
    let mut previous_base = f32::MIN;
    for row in rows {
        let first = row.first()?;
        let single = (row.len() == 1).then(|| column_of(first)).flatten();
        // Baris tunggal yang rapat di bawah kolom selain pertama adalah lanjutan sel di atasnya.
        let wraps = single.is_some_and(|column| column > 0)
            && first.base - previous_base < first.size * 1.6;
        previous_base = first.base;
        if !wraps || lines.is_empty() {
            lines.push(vec![Vec::new(); columns.len()]);
            tops.push(
                row.iter()
                    .map(|chunk| chunk.area.y0)
                    .fold(f32::MAX, f32::min),
            );
        }
        let target = lines.last_mut()?;
        for chunk in row {
            target[column_of(chunk)?].push(chunk.clone());
        }
    }
    let area = rows
        .iter()
        .flatten()
        .map(|chunk| chunk.area)
        .reduce(Rect::union)?;
    let mut edges = vec![columns[0].0];
    edges.extend(columns.windows(2).map(|pair| (pair[0].1 + pair[1].0) / 2.0));
    edges.push(columns[columns.len() - 1].1);
    let bottoms = tops.iter().copied().skip(1).chain([area.y1]);
    let heights = tops
        .iter()
        .zip(bottoms)
        .map(|(top, bottom)| bottom - top)
        .collect();
    let cells = lines
        .into_iter()
        .enumerate()
        .flat_map(|(row, cells)| {
            cells
                .into_iter()
                .enumerate()
                .map(move |(column, lines)| Cell {
                    row,
                    column,
                    rows: 1,
                    columns: 1,
                    lines: rows_to_lines(lines),
                })
        })
        .collect();
    Some(Table {
        area,
        columns: edges.windows(2).map(|pair| pair[1] - pair[0]).collect(),
        rows: heights,
        cells,
        bordered: false,
    })
}

enum Item {
    Chunk(Chunk),
    Table(Table),
    Picture(Picture),
}

impl Item {
    fn area(&self) -> Rect {
        match self {
            Self::Chunk(chunk) => chunk.area,
            Self::Table(table) => table.area,
            Self::Picture(picture) => picture.area,
        }
    }
}

/// Memisahkan halaman dua kolom, supaya kolom kiri selesai dibaca sebelum kolom kanan.
fn reading_order(mut items: Vec<Item>, width: f32) -> Vec<Vec<Item>> {
    items.sort_by(|a, b| {
        let (a, b) = (a.area(), b.area());
        a.y0.total_cmp(&b.y0).then(a.x0.total_cmp(&b.x0))
    });
    let Some(gutter) = find_gutter(&items, width) else {
        return vec![items];
    };
    let mut columns = Vec::new();
    let (mut left, mut right, mut full) = (Vec::new(), Vec::new(), Vec::new());
    for item in items {
        let area = item.area();
        if area.x1 <= gutter || area.x0 >= gutter {
            if !full.is_empty() {
                columns.push(std::mem::take(&mut full));
            }
            if area.x1 <= gutter {
                left.push(item);
            } else {
                right.push(item);
            }
        } else {
            columns.extend([std::mem::take(&mut left), std::mem::take(&mut right)]);
            full.push(item);
        }
    }
    columns.extend([left, right, full]);
    columns.retain(|column| !column.is_empty());
    columns
}

fn find_gutter(items: &[Item], width: f32) -> Option<f32> {
    let chunks: Vec<_> = items
        .iter()
        .filter(|item| matches!(item, Item::Chunk(_)))
        .map(Item::area)
        .collect();
    (30..=70)
        .map(|percent| width * percent as f32 / 100.0)
        .filter_map(|x| {
            let left: Vec<_> = chunks.iter().filter(|area| area.x1 <= x).collect();
            let right: Vec<_> = chunks.iter().filter(|area| area.x0 >= x).collect();
            let crossing = chunks.len() - left.len() - right.len();
            // Baris di kedua sisi harus berdampingan dan cukup lebar untuk disebut kolom.
            let beside = left
                .iter()
                .filter(|l| {
                    l.width() > width * 0.15
                        && right
                            .iter()
                            .any(|r| r.width() > width * 0.15 && r.y0 < l.y1 && r.y1 > l.y0)
                })
                .count();
            (beside >= 4 && crossing <= beside).then_some((x, crossing))
        })
        .min_by_key(|(_, crossing)| *crossing)
        .map(|(x, _)| x)
}

fn join_paragraphs(items: Vec<Item>) -> Vec<Block> {
    let column = items
        .iter()
        .filter(|item| matches!(item, Item::Chunk(_)))
        .map(Item::area)
        .reduce(Rect::union);
    let mut blocks = Vec::new();
    let mut open: Vec<Chunk> = Vec::new();
    let Some(column) = column else {
        blocks.extend(items.into_iter().filter_map(finished));
        return blocks;
    };
    let close = |open: &mut Vec<Chunk>, blocks: &mut Vec<Block>| {
        if !open.is_empty() {
            let paragraph = paragraph(std::mem::take(open), column);
            blocks.push(Block::Paragraph(paragraph));
        }
    };
    // Potongan pada garis dasar yang sama disatukan dengan tab, misalnya "Nomor    12 Mei".
    let mut lines: Vec<Item> = Vec::new();
    for item in items {
        match (lines.last_mut(), item) {
            (Some(Item::Chunk(last)), Item::Chunk(chunk))
                if !last.turned
                    && !chunk.turned
                    && (last.base - chunk.base).abs() < last.size * 0.35
                    && chunk.area.x0 > last.area.x1 =>
            {
                last.append("\t", chunk);
            }
            (_, item) => lines.push(item),
        }
    }
    for item in lines {
        match item {
            Item::Chunk(chunk) => {
                if open
                    .last()
                    .is_some_and(|last| !continues(last, &chunk, column))
                {
                    close(&mut open, &mut blocks);
                }
                open.push(chunk);
            }
            other => {
                close(&mut open, &mut blocks);
                blocks.extend(finished(other));
            }
        }
    }
    close(&mut open, &mut blocks);
    blocks
}

fn finished(item: Item) -> Option<Block> {
    match item {
        Item::Chunk(_) => None,
        Item::Table(table) => Some(Block::Table(table)),
        Item::Picture(picture) => Some(Block::Picture(picture)),
    }
}

fn starts_list_item(text: &str) -> bool {
    let first = text.split_whitespace().next().unwrap_or_default();
    if matches!(
        first,
        "•" | "-" | "–" | "*" | "·" | "▪" | "◦" | "●" | "○" | "■" | ""
    ) {
        return true;
    }
    let Some(label) = first.strip_suffix(['.', ')']) else {
        return false;
    };
    let label = label.trim_start_matches('(');
    !label.is_empty()
        && label.len() <= 3
        && (label.chars().all(|c| c.is_ascii_digit())
            || (label.len() == 1 && label.chars().all(char::is_alphabetic)))
}

/// Apakah `next` lanjutan paragraf yang diakhiri `last`.
fn continues(last: &Chunk, next: &Chunk, column: Rect) -> bool {
    let size = last.size.max(next.size);
    let step = next.base - last.base;
    if last.turned || next.turned || last.text().contains('\t') || next.text().contains('\t') {
        return false;
    }
    let same_size = (last.size - next.size).abs() < size * 0.12;
    // Baris yang berhenti jauh sebelum tepi kanan menandai akhir paragraf.
    let reaches_edge = column.x1 - last.area.x1 < column.width() * 0.18;
    let centered = |chunk: &Chunk| {
        let offset = chunk.area.center().0 - column.center().0;
        offset.abs() < column.width() * 0.02 && chunk.area.x0 - column.x0 > size
    };
    same_size
        && step > 0.0
        && step < size * 1.9
        && (reaches_edge || (centered(last) && centered(next)))
        && !starts_list_item(&next.text())
        && last.spans.last().map(|s| s.style.bold) == next.spans.first().map(|s| s.style.bold)
}

fn paragraph(lines: Vec<Chunk>, column: Rect) -> Paragraph {
    let count = lines.len();
    let size = lines.iter().map(|line| line.size).fold(0.0, f32::max);
    let left = lines
        .iter()
        .map(|line| line.area.x0)
        .fold(f32::MAX, f32::min);
    let area = lines
        .iter()
        .map(|line| line.area)
        .reduce(Rect::union)
        .unwrap_or(column);
    let slack = column.width() * 0.02 + 1.0;
    let align = if lines.iter().all(|line| {
        (line.area.center().0 - column.center().0).abs() < slack && line.area.x0 - column.x0 > size
    }) {
        Align::Center
    } else if lines.iter().all(|line| {
        column.x1 - line.area.x1 < slack && line.area.x0 - column.x0 > column.width() * 0.35
    }) {
        Align::Right
    } else {
        Align::Left
    };
    let mut spans: Vec<Span> = Vec::new();
    for line in lines {
        if let Some(last) = spans.last_mut() {
            // Tanda hubung di akhir baris dipertahankan: "anak-" + "anak" tetap "anak-anak".
            if !last.text.ends_with('-') {
                last.text.push(' ');
            }
        }
        for span in line.spans {
            push_span(&mut spans, span);
        }
    }
    let indent = if align == Align::Left && left - column.x0 > 6.0 {
        left - column.x0
    } else {
        0.0
    };
    Paragraph {
        area,
        spans,
        size,
        align,
        indent,
        lines: count,
    }
}

/// Ukuran huruf yang dipakai sebagian besar teks.
pub fn body_size<'a>(paragraphs: impl Iterator<Item = &'a Paragraph>) -> f32 {
    let mut weights: std::collections::BTreeMap<u32, usize> = Default::default();
    for paragraph in paragraphs {
        for span in &paragraph.spans {
            *weights
                .entry((span.style.size * 2.0).round() as u32)
                .or_default() += span.text.chars().count();
        }
    }
    weights
        .into_iter()
        .max_by_key(|(_, count)| *count)
        .map_or(11.0, |(size, _)| size as f32 / 2.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn write(page: &mut Page, x: f32, y: f32, size: f32, text: &str) {
        for (index, c) in text.chars().enumerate() {
            let x0 = x + index as f32 * size * 0.5;
            page.glyphs.push(Glyph {
                text: c,
                x0,
                x1: x0 + size * 0.5,
                base: y,
                style: Style {
                    size,
                    bold: false,
                    italic: false,
                    font: "Arial".into(),
                    color: "000000".into(),
                },
                turned: false,
            });
        }
    }

    fn blank() -> Page {
        Page {
            width: 595.0,
            height: 842.0,
            ..Page::default()
        }
    }

    fn texts(blocks: &[Block]) -> Vec<String> {
        blocks
            .iter()
            .map(|block| match block {
                Block::Paragraph(paragraph) => paragraph.text(),
                Block::Table(table) => format!("[{}]", table.cells.len()),
                Block::Picture(_) => "gambar".into(),
            })
            .collect()
    }

    fn grid(table: &Table) -> Vec<Vec<String>> {
        let mut rows = vec![vec![String::new(); table.columns.len()]; table.rows.len()];
        for cell in &table.cells {
            rows[cell.row][cell.column] = cell.text();
        }
        rows
    }

    #[test]
    fn wrapped_lines_become_one_paragraph() {
        let mut page = blank();
        write(&mut page, 50.0, 100.0, 10.0, &"kata ".repeat(16));
        write(
            &mut page,
            50.0,
            114.0,
            10.0,
            &format!("{}anak-", "kata ".repeat(15)),
        );
        write(&mut page, 50.0, 128.0, 10.0, "anak selesai.");
        write(&mut page, 50.0, 142.0, 10.0, "Paragraf baru.");
        write(&mut page, 50.0, 156.0, 10.0, "1. Butir pertama");
        let blocks = texts(&analyse(page));
        assert_eq!(blocks.len(), 3, "{blocks:?}");
        assert!(blocks[0].ends_with("anak-anak selesai."));
        assert_eq!(blocks[1], "Paragraf baru.");
    }

    #[test]
    fn two_columns_are_read_one_after_the_other() {
        let mut page = blank();
        write(
            &mut page,
            50.0,
            60.0,
            20.0,
            "Judul yang membentang di atas dua kolom",
        );
        for line in 0..6 {
            let y = 100.0 + line as f32 * 14.0;
            write(
                &mut page,
                50.0,
                y,
                10.0,
                &format!("kiri{line} {}", "a".repeat(40)),
            );
            write(
                &mut page,
                320.0,
                y,
                10.0,
                &format!("kanan{line} {}", "b".repeat(40)),
            );
        }
        let blocks = texts(&analyse(page));
        let all = blocks.join(" ");
        assert!(all.find("Judul") < all.find("kiri0"));
        assert!(all.find("kiri5") < all.find("kanan0"), "{all}");
        assert!(!blocks.iter().any(|text| text.starts_with('[')));
    }

    #[test]
    fn aligned_columns_become_a_table() {
        let mut page = blank();
        for (index, row) in [
            ["Nama", "Kota", "Nilai"],
            ["Budi", "Bandung", "10"],
            ["Siti", "Medan", "7"],
        ]
        .iter()
        .enumerate()
        {
            for (column, text) in row.iter().enumerate() {
                let (x, y) = (50.0 + column as f32 * 120.0, 100.0 + index as f32 * 16.0);
                write(&mut page, x, y, 10.0, text);
            }
        }
        // Lanjutan sel kolom kedua yang terlipat.
        write(&mut page, 170.0, 144.0, 10.0, "Kota");
        let (tables, rest) = find_tables(&page);
        assert_eq!((tables.len(), rest.len()), (1, 0));
        assert_eq!(grid(&tables[0])[2], ["Siti", "Medan Kota", "7"]);
    }

    #[test]
    fn missing_rules_merge_cells() {
        let mut page = blank();
        // 2 baris x 3 kolom; garis di antara kolom 1 dan 2 tidak ada pada baris pertama.
        page.horizontal = [100.0, 120.0, 140.0]
            .map(|at| Rule {
                at,
                from: 50.0,
                to: 350.0,
            })
            .into();
        page.vertical = [
            (50.0, 100.0),
            (150.0, 120.0),
            (250.0, 100.0),
            (350.0, 100.0),
        ]
        .map(|(at, from)| Rule {
            at,
            from,
            to: 140.0,
        })
        .into();
        write(&mut page, 60.0, 114.0, 10.0, "Gabungan");
        write(&mut page, 260.0, 114.0, 10.0, "C");
        for (x, text) in [(60.0, "a"), (145.0, "b"), (260.0, "c")] {
            write(&mut page, x + 10.0, 134.0, 10.0, text);
        }
        let (tables, rest) = find_tables(&page);
        assert_eq!((tables.len(), rest.len()), (1, 0));
        let first = &tables[0].cells[0];
        assert_eq!((first.columns, first.text().as_str()), (2, "Gabungan"));
        assert_eq!(grid(&tables[0])[1], ["a", "b", "c"]);
    }

    #[test]
    fn list_labels_are_recognised() {
        for text in ["• satu", "- satu", "12. dua", "a) tiga", "(3) empat"] {
            assert!(starts_list_item(text), "{text}");
        }
        for text in ["Tahun 2024.", "2024. adalah", "Dr. Budi", "satu"] {
            assert!(!starts_list_item(text), "{text}");
        }
    }
}
