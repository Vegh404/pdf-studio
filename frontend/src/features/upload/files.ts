import type { FileFormat, Limits, Tool } from '../../lib/api';
import type { Dictionary, Message } from '../../lib/i18n';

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

export function formatSize(bytes: number, { locale }: Dictionary): string {
  if (bytes < 1024) return `${bytes} B`;
  const number = new Intl.NumberFormat(locale, { maximumFractionDigits: 1 });
  if (bytes < 1024 * 1024) return `${number.format(bytes / 1024)} KB`;
  return `${number.format(bytes / (1024 * 1024))} MB`;
}

/** Pemeriksaan cepat sebelum mengunggah. Server tetap memeriksa ulang isi file. */
export function checkFile(file: File, tool: Tool, limits: Limits): Message | null {
  const name = file.name.toLowerCase();
  const extensions = acceptedExtensions(tool);
  if (!extensions.some((extension) => name.endsWith(extension))) {
    return (t) => t.upload.wrongType(extensions.join(', '));
  }
  if (file.size === 0) return (t) => t.upload.empty;
  if (file.size > limits.max_upload_bytes) {
    return (t) => t.upload.tooLarge(formatSize(limits.max_upload_bytes, t));
  }
  return null;
}

export const isPdf = (name: string) => /\.pdf$/i.test(name);
export const isImage = (name: string) => /\.(jpe?g|png)$/i.test(name);
