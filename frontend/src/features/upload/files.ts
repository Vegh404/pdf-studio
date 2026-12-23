import type { FileFormat, Limits, Tool } from '../../lib/api';

const EXTENSIONS: Record<FileFormat, string[]> = {
  pdf: ['.pdf'],
  docx: ['.docx'],
  xlsx: ['.xlsx'],
  pptx: ['.pptx'],
  jpeg: ['.jpg', '.jpeg'],
  png: ['.png'],
};

export const acceptedExtensions = (tool: Tool) => tool.accepts.flatMap((f) => EXTENSIONS[f]);

export const maxFiles = (tool: Tool, limits: Limits) =>
  tool.multiple ? limits.max_files_per_job : 1;

const number = new Intl.NumberFormat('id-ID', { maximumFractionDigits: 1 });

export function formatSize(bytes: number): string {
  if (bytes < 1024) return `${bytes} B`;
  if (bytes < 1024 * 1024) return `${number.format(bytes / 1024)} KB`;
  return `${number.format(bytes / (1024 * 1024))} MB`;
}

/** Pemeriksaan cepat sebelum mengunggah. Server tetap memeriksa ulang isi file. */
export function checkFile(file: File, tool: Tool, limits: Limits): string | null {
  const name = file.name.toLowerCase();
  const extensions = acceptedExtensions(tool);
  if (!extensions.some((extension) => name.endsWith(extension))) {
    return `Tool ini hanya menerima ${extensions.join(', ')}.`;
  }
  if (file.size === 0) return 'File ini kosong.';
  if (file.size > limits.max_upload_bytes) {
    return `Ukuran file melebihi batas ${formatSize(limits.max_upload_bytes)}.`;
  }
  return null;
}

export const isPdf = (name: string) => /\.pdf$/i.test(name);
export const isImage = (name: string) => /\.(jpe?g|png)$/i.test(name);
