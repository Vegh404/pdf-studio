//! Katalog tool. Sebuah tool baru boleh `Available` setelah pemrosesnya nyata dan teruji.

use crate::models::{
    Tool,
    ToolCategory::{self, Convert, Edit, Ocr, Optimize, Organize},
    ToolStatus,
};

const fn soon(
    id: &'static str,
    name: &'static str,
    description: &'static str,
    category: ToolCategory,
) -> Tool {
    Tool {
        id,
        name,
        description,
        category,
        status: ToolStatus::ComingSoon,
    }
}

pub static TOOLS: &[Tool] = &[
    soon(
        "merge",
        "Gabung PDF",
        "Satukan beberapa PDF dengan urutan pilihan Anda.",
        Organize,
    ),
    soon(
        "split",
        "Pisah PDF",
        "Ambil halaman atau rentang menjadi file sendiri.",
        Organize,
    ),
    soon(
        "compress",
        "Kompres PDF",
        "Perkecil ukuran file dan lihat selisihnya.",
        Optimize,
    ),
    soon(
        "docx-to-pdf",
        "Word ke PDF",
        "Ubah dokumen DOCX menjadi PDF.",
        Convert,
    ),
    soon(
        "xlsx-to-pdf",
        "Excel ke PDF",
        "Ubah lembar kerja XLSX menjadi PDF.",
        Convert,
    ),
    soon(
        "pptx-to-pdf",
        "PowerPoint ke PDF",
        "Ubah presentasi PPTX menjadi PDF.",
        Convert,
    ),
    soon(
        "pdf-to-docx",
        "PDF ke Word",
        "Susun ulang teks menjadi dokumen editable.",
        Convert,
    ),
    soon(
        "pdf-to-xlsx",
        "PDF ke Excel",
        "Deteksi tabel menjadi baris dan kolom.",
        Convert,
    ),
    soon(
        "pdf-to-pptx",
        "PDF ke PowerPoint",
        "Susun ulang halaman menjadi slide.",
        Convert,
    ),
    soon(
        "image-to-pdf",
        "Gambar ke PDF",
        "Jadikan JPG dan PNG satu file PDF.",
        Convert,
    ),
    soon(
        "pdf-to-image",
        "PDF ke Gambar",
        "Ekspor halaman menjadi JPG atau PNG.",
        Convert,
    ),
    soon(
        "edit",
        "Edit PDF",
        "Tambah teks, gambar, sorotan, dan tanda tangan.",
        Edit,
    ),
    soon("ocr", "OCR", "Kenali teks pada dokumen hasil scan.", Ocr),
];

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use super::*;

    #[test]
    fn tool_ids_are_unique() {
        let ids: HashSet<_> = TOOLS.iter().map(|tool| tool.id).collect();
        assert_eq!(ids.len(), TOOLS.len());
    }
}
