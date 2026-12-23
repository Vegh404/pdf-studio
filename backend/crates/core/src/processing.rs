//! Katalog tool. Sebuah tool baru boleh `Available` setelah pemrosesnya nyata dan teruji.

use crate::{
    formats::FileFormat::{self, Docx, Jpeg, Pdf, Png, Pptx, Xlsx},
    models::{
        Tool,
        ToolCategory::{self, Convert, Edit, Ocr, Optimize, Organize},
        ToolStatus,
    },
};

const fn upload_only(
    id: &'static str,
    name: &'static str,
    description: &'static str,
    category: ToolCategory,
    accepts: &'static [FileFormat],
    multiple: bool,
) -> Tool {
    Tool {
        id,
        name,
        description,
        category,
        status: ToolStatus::UploadOnly,
        accepts,
        multiple,
    }
}

pub static TOOLS: &[Tool] = &[
    upload_only(
        "merge",
        "Gabung PDF",
        "Satukan beberapa PDF dengan urutan pilihan Anda.",
        Organize,
        &[Pdf],
        true,
    ),
    upload_only(
        "split",
        "Pisah PDF",
        "Ambil halaman atau rentang menjadi file sendiri.",
        Organize,
        &[Pdf],
        false,
    ),
    upload_only(
        "compress",
        "Kompres PDF",
        "Perkecil ukuran file dan lihat selisihnya.",
        Optimize,
        &[Pdf],
        false,
    ),
    upload_only(
        "docx-to-pdf",
        "Word ke PDF",
        "Ubah dokumen DOCX menjadi PDF.",
        Convert,
        &[Docx],
        false,
    ),
    upload_only(
        "xlsx-to-pdf",
        "Excel ke PDF",
        "Ubah lembar kerja XLSX menjadi PDF.",
        Convert,
        &[Xlsx],
        false,
    ),
    upload_only(
        "pptx-to-pdf",
        "PowerPoint ke PDF",
        "Ubah presentasi PPTX menjadi PDF.",
        Convert,
        &[Pptx],
        false,
    ),
    upload_only(
        "pdf-to-docx",
        "PDF ke Word",
        "Susun ulang teks menjadi dokumen editable.",
        Convert,
        &[Pdf],
        false,
    ),
    upload_only(
        "pdf-to-xlsx",
        "PDF ke Excel",
        "Deteksi tabel menjadi baris dan kolom.",
        Convert,
        &[Pdf],
        false,
    ),
    upload_only(
        "pdf-to-pptx",
        "PDF ke PowerPoint",
        "Susun ulang halaman menjadi slide.",
        Convert,
        &[Pdf],
        false,
    ),
    upload_only(
        "image-to-pdf",
        "Gambar ke PDF",
        "Jadikan JPG dan PNG satu file PDF.",
        Convert,
        &[Jpeg, Png],
        true,
    ),
    upload_only(
        "pdf-to-image",
        "PDF ke Gambar",
        "Ekspor halaman menjadi JPG atau PNG.",
        Convert,
        &[Pdf],
        false,
    ),
    upload_only(
        "edit",
        "Edit PDF",
        "Tambah teks, gambar, sorotan, dan tanda tangan.",
        Edit,
        &[Pdf],
        false,
    ),
    upload_only(
        "ocr",
        "OCR",
        "Kenali teks pada dokumen hasil scan.",
        Ocr,
        &[Pdf, Jpeg, Png],
        false,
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
