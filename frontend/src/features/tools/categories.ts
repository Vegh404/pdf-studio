import type { ToolCategory } from '../../lib/api';

/** Kelas ditulis lengkap agar terdeteksi Tailwind. */
export const CATEGORIES: Record<ToolCategory, { text: string; tint: string }> = {
  organize: { text: 'text-organize', tint: 'bg-organize/12' },
  convert: { text: 'text-convert', tint: 'bg-convert/12' },
  optimize: { text: 'text-optimize', tint: 'bg-optimize/12' },
  edit: { text: 'text-edit', tint: 'bg-edit/12' },
  ocr: { text: 'text-ocr', tint: 'bg-ocr/12' },
  secure: { text: 'text-secure', tint: 'bg-secure/12' },
};

export const CATEGORY_ORDER = Object.keys(CATEGORIES) as ToolCategory[];
