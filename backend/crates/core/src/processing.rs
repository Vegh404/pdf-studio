//! Katalog tool. Sebuah tool baru boleh `Available` setelah pemrosesnya nyata dan teruji.

pub mod edit;
pub mod options;

use crate::{
    formats::FileFormat::{self, Docx, Jpeg, Pdf, Png, Pptx, Xlsx},
    language::Text,
    models::{
        Tool,
        ToolCategory::{self, Convert, Edit, Ocr, Optimize, Organize, Secure},
        ToolStatus::{self, Available},
    },
};

const fn text(id: &'static str, en: &'static str) -> Text {
    Text { id, en }
}

const fn tool(
    id: &'static str,
    name: Text,
    description: Text,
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
        text("Gabung PDF", "Merge PDF"),
        text(
            "Satukan beberapa PDF dengan urutan pilihan Anda.",
            "Combine several PDFs in the order you choose.",
        ),
        Organize,
        &[Pdf],
        true,
        Available,
    ),
    tool(
        "split",
        text("Pisah PDF", "Split PDF"),
        text(
            "Ambil halaman atau rentang menjadi file sendiri.",
            "Turn pages or ranges into separate files.",
        ),
        Organize,
        &[Pdf],
        false,
        Available,
    ),
    tool(
        "organize",
        text("Atur Halaman", "Organize Pages"),
        text(
            "Putar, hapus, urutkan, atau gandakan halaman.",
            "Rotate, delete, reorder, or duplicate pages.",
        ),
        Organize,
        &[Pdf],
        false,
        Available,
    ),
    tool(
        "compress",
        text("Kompres PDF", "Compress PDF"),
        text(
            "Perkecil ukuran file dan lihat selisihnya.",
            "Reduce the file size and see the difference.",
        ),
        Optimize,
        &[Pdf],
        false,
        Available,
    ),
    tool(
        "docx-to-pdf",
        text("Word ke PDF", "Word to PDF"),
        text(
            "Ubah dokumen DOCX menjadi PDF.",
            "Turn DOCX documents into PDF.",
        ),
        Convert,
        &[Docx],
        false,
        Available,
    ),
    tool(
        "xlsx-to-pdf",
        text("Excel ke PDF", "Excel to PDF"),
        text(
            "Ubah lembar kerja XLSX menjadi PDF.",
            "Turn XLSX workbooks into PDF.",
        ),
        Convert,
        &[Xlsx],
        false,
        Available,
    ),
    tool(
        "pptx-to-pdf",
        text("PowerPoint ke PDF", "PowerPoint to PDF"),
        text(
            "Ubah presentasi PPTX menjadi PDF.",
            "Turn PPTX presentations into PDF.",
        ),
        Convert,
        &[Pptx],
        false,
        Available,
    ),
    tool(
        "pdf-to-docx",
        text("PDF ke Word", "PDF to Word"),
        text(
            "Susun ulang teks menjadi dokumen editable.",
            "Rebuild the text as an editable document.",
        ),
        Convert,
        &[Pdf],
        false,
        Available,
    ),
    tool(
        "pdf-to-xlsx",
        text("PDF ke Excel", "PDF to Excel"),
        text(
            "Deteksi tabel menjadi baris dan kolom.",
            "Detect tables as rows and columns.",
        ),
        Convert,
        &[Pdf],
        false,
        Available,
    ),
    tool(
        "pdf-to-pptx",
        text("PDF ke PowerPoint", "PDF to PowerPoint"),
        text(
            "Susun ulang halaman menjadi slide.",
            "Rebuild pages as slides.",
        ),
        Convert,
        &[Pdf],
        false,
        Available,
    ),
    tool(
        "image-to-pdf",
        text("Gambar ke PDF", "Images to PDF"),
        text(
            "Jadikan JPG dan PNG satu file PDF.",
            "Turn JPG and PNG files into one PDF.",
        ),
        Convert,
        &[Jpeg, Png],
        true,
        Available,
    ),
    tool(
        "pdf-to-image",
        text("PDF ke Gambar", "PDF to Images"),
        text(
            "Ekspor halaman menjadi JPG atau PNG.",
            "Export pages as JPG or PNG.",
        ),
        Convert,
        &[Pdf],
        false,
        Available,
    ),
    tool(
        "edit",
        text("Edit PDF", "Edit PDF"),
        text(
            "Tambah teks, gambar, sorotan, dan tanda tangan.",
            "Add text, images, highlights, and signatures.",
        ),
        Edit,
        &[Pdf],
        false,
        Available,
    ),
    tool(
        "sign",
        text("Tanda Tangan PDF", "Sign PDF"),
        text(
            "Gambar tanda tangan Anda lalu taruh di halaman.",
            "Draw your signature and place it on the page.",
        ),
        Edit,
        &[Pdf],
        false,
        Available,
    ),
    tool(
        "watermark",
        text("Watermark PDF", "Watermark PDF"),
        text(
            "Beri tulisan samar di setiap halaman.",
            "Put faint text across every page.",
        ),
        Edit,
        &[Pdf],
        false,
        Available,
    ),
    tool(
        "page-numbers",
        text("Nomor Halaman", "Page Numbers"),
        text(
            "Tambahkan nomor di posisi pilihan Anda.",
            "Add numbers in the position you choose.",
        ),
        Edit,
        &[Pdf],
        false,
        Available,
    ),
    tool(
        "ocr",
        text("OCR", "OCR"),
        text(
            "Kenali teks pada dokumen hasil scan.",
            "Recognize text in scanned documents.",
        ),
        Ocr,
        &[Pdf, Jpeg, Png],
        false,
        Available,
    ),
    tool(
        "repair",
        text("Perbaiki PDF", "Repair PDF"),
        text(
            "Selamatkan isi PDF yang rusak atau terpotong.",
            "Recover what is left of a damaged or cut-off PDF.",
        ),
        Optimize,
        &[Pdf],
        false,
        Available,
    ),
    tool(
        "lock",
        text("Kunci PDF", "Lock PDF"),
        text(
            "Pasang password supaya tidak semua orang bisa membuka.",
            "Add a password so that not everyone can open it.",
        ),
        Secure,
        &[Pdf],
        false,
        Available,
    ),
    tool(
        "unlock",
        text("Buka Kunci PDF", "Unlock PDF"),
        text(
            "Hapus password dari PDF, asal Anda tahu password-nya.",
            "Remove the password from a PDF if you know it.",
        ),
        Secure,
        &[Pdf],
        false,
        Available,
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
