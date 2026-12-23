import {
  FileImage,
  FileSpreadsheet,
  FileText,
  Images,
  LayoutGrid,
  Merge,
  PenLine,
  Presentation,
  ScanText,
  Shrink,
  Split,
  type LucideIcon,
} from 'lucide-react';

const ICONS: Record<string, LucideIcon> = {
  merge: Merge,
  split: Split,
  organize: LayoutGrid,
  compress: Shrink,
  'docx-to-pdf': FileText,
  'pdf-to-docx': FileText,
  'xlsx-to-pdf': FileSpreadsheet,
  'pdf-to-xlsx': FileSpreadsheet,
  'pptx-to-pdf': Presentation,
  'pdf-to-pptx': Presentation,
  'image-to-pdf': Images,
  'pdf-to-image': FileImage,
  edit: PenLine,
  ocr: ScanText,
};

export function ToolIcon({ id }: { id: string }) {
  const Icon = ICONS[id] ?? FileText;
  return <Icon size={22} aria-hidden />;
}
