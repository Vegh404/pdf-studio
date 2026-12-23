//! Katalog tool. Sebuah tool baru boleh `Available` setelah pemrosesnya nyata dan teruji.

pub mod options;

use crate::{
    formats::FileFormat::{self, Docx, Jpeg, Pdf, Png, Pptx, Xlsx},
    models::{
        Tool,
        ToolCategory::{self, Convert, Edit, Ocr, Optimize, Organize},
        ToolStatus::{self, Available, UploadOnly},
    },
};

const fn tool(
    id: &'static str,
    name: &'static str,
    description: &'static str,
    category: ToolCategory,
    accepts: &'static [FileFormat],
    multiple: bool,
    status: ToolStatus,
) -> Tool {
    Tool {
        id,
        name,
        description,
        category,
        status,
        accepts,
        multiple,
    }
}

pub static TOOLS: &[Tool] = &[
    tool(
        "merge",
        "Gabung PDF",
        "Satukan beberapa PDF dengan urutan pilihan Anda.",
        Organize,
        &[Pdf],
        true,
        Available,
    ),
    tool(
        "split",
        "Pisah PDF",
        "Ambil halaman atau rentang menjadi file sendiri.",
        Organize,
        &[Pdf],
        false,
        Available,
    ),
    tool(
        "organize",
        "Atur Halaman",
        "Putar, hapus, urutkan, atau gandakan halaman.",
        Organize,
        &[Pdf],
        false,
        Available,
    ),
    tool(
        "compress",
        "Kompres PDF",
        "Perkecil ukuran file dan lihat selisihnya.",
        Optimize,
        &[Pdf],
        false,
        Available,
    ),
    tool(
        "docx-to-pdf",
        "Word ke PDF",
        "Ubah dokumen DOCX menjadi PDF.",
        Convert,
        &[Docx],
        false,
        UploadOnly,
    ),
    tool(
        "xlsx-to-pdf",
        "Excel ke PDF",
        "Ubah lembar kerja XLSX menjadi PDF.",
        Convert,
        &[Xlsx],
        false,
        UploadOnly,
    ),
    tool(
        "pptx-to-pdf",
        "PowerPoint ke PDF",
        "Ubah presentasi PPTX menjadi PDF.",
        Convert,
        &[Pptx],
        false,
        UploadOnly,
    ),
    tool(
        "pdf-to-docx",
        "PDF ke Word",
        "Susun ulang teks menjadi dokumen editable.",
        Convert,
        &[Pdf],
        false,
        UploadOnly,
    ),
    tool(
        "pdf-to-xlsx",
        "PDF ke Excel",
        "Deteksi tabel menjadi baris dan kolom.",
        Convert,
        &[Pdf],
        false,
        UploadOnly,
    ),
    tool(
        "pdf-to-pptx",
        "PDF ke PowerPoint",
        "Susun ulang halaman menjadi slide.",
        Convert,
        &[Pdf],
        false,
        UploadOnly,
    ),
    tool(
        "image-to-pdf",
        "Gambar ke PDF",
        "Jadikan JPG dan PNG satu file PDF.",
        Convert,
        &[Jpeg, Png],
        true,
        UploadOnly,
    ),
    tool(
        "pdf-to-image",
        "PDF ke Gambar",
        "Ekspor halaman menjadi JPG atau PNG.",
        Convert,
        &[Pdf],
        false,
        UploadOnly,
    ),
    tool(
        "edit",
        "Edit PDF",
        "Tambah teks, gambar, sorotan, dan tanda tangan.",
        Edit,
        &[Pdf],
        false,
        UploadOnly,
    ),
    tool(
        "ocr",
        "OCR",
        "Kenali teks pada dokumen hasil scan.",
        Ocr,
        &[Pdf, Jpeg, Png],
        false,
        UploadOnly,
    ),
];

pub fn find_tool(id: &str) -> Option<&'static Tool> {
    TOOLS.iter().find(|tool| tool.id == id)
}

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
