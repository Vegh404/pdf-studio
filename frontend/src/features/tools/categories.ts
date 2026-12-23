import type { ToolCategory } from '../../lib/api';

/** Kelas ditulis lengkap agar terdeteksi Tailwind. */
export const CATEGORIES: Record<ToolCategory, { label: string; text: string; tint: string }> = {
  organize: { label: 'Atur halaman', text: 'text-organize', tint: 'bg-organize/12' },
  convert: { label: 'Konversi', text: 'text-convert', tint: 'bg-convert/12' },
  optimize: { label: 'Optimasi', text: 'text-optimize', tint: 'bg-optimize/12' },
  edit: { label: 'Edit', text: 'text-edit', tint: 'bg-edit/12' },
  ocr: { label: 'OCR', text: 'text-ocr', tint: 'bg-ocr/12' },
};

export const CATEGORY_ORDER = Object.keys(CATEGORIES) as ToolCategory[];
