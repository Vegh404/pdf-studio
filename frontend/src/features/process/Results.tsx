import { Download, Eye } from 'lucide-react';
import { useState } from 'react';
import { downloadUrl, type JobFile } from '../../lib/api';
import { ImageViewer } from '../pdf/ImageViewer';
import { PdfViewer } from '../pdf/PdfViewer';
import { formatSize, isImage, isPdf } from '../upload/files';

interface Props {
  toolId: string;
  jobId: string;
  files: JobFile[];
}

const ICON_BUTTON =
  'grid size-11 shrink-0 cursor-pointer place-items-center rounded-lg text-muted transition-colors hover:text-ink';
const percent = new Intl.NumberFormat('id-ID', { style: 'percent', maximumFractionDigits: 1 });

function Savings({ before, after }: { before: number; after: number }) {
  const rows = [
    ['Ukuran awal', formatSize(before)],
    ['Ukuran akhir', formatSize(after)],
    ['Lebih kecil', percent.format(1 - after / before)],
  ];
  return (
    <dl className="grid grid-cols-3 gap-3 border-b [&>div:last-child>dd]:text-optimize border-line px-5 py-4">
      {rows.map(([term, value]) => (
        <div key={term}>
          <dt className="text-sm text-muted">{term}</dt>
          <dd className="text-lg font-extrabold tabular-nums">{value}</dd>
        </div>
      ))}
    </dl>
  );
}

const REBUILT: Record<string, string> = {
  'pdf-to-docx': 'Word',
  'pdf-to-xlsx': 'Excel',
  'pdf-to-pptx': 'PowerPoint',
};

export function Results({ toolId, jobId, files }: Props) {
  const [opened, setOpened] = useState<JobFile | null>(null);
  const outputs = files.filter((file) => file.role === 'output');
  const archive = files.find((file) => file.role === 'archive');
  const input = files.find((file) => file.role === 'input');
  const [first] = outputs;
  if (!first) return null;
  const main = archive ?? first;
  const Viewer = opened && isImage(opened.name) ? ImageViewer : PdfViewer;
  const rebuilt = REBUILT[toolId];

  return (
    <section
      aria-labelledby="hasil"
      className="mt-6 rounded-2xl border border-line bg-surface shadow-card"
    >
      <div className="flex flex-wrap items-center justify-between gap-3 border-b border-line px-5 py-4">
        <h2 id="hasil" className="text-lg font-bold">
          {outputs.length > 1 ? `${outputs.length} file siap diunduh` : 'File siap diunduh'}
        </h2>
        <a
          href={downloadUrl(jobId, main.id)}
          download
          className="inline-flex min-h-12 items-center gap-2 rounded-xl bg-brand px-5 font-bold text-on-brand"
        >
          <Download size={18} aria-hidden />
          {archive ? 'Unduh semua (ZIP)' : 'Unduh hasil'}
        </a>
      </div>
      {toolId === 'compress' && input && (
        <Savings before={input.size_bytes} after={first.size_bytes} />
      )}
      {rebuilt && (
        <p className="border-b border-line px-5 py-3 text-sm leading-relaxed text-muted">
          Disusun ulang dari PDF. Buka di {rebuilt} dan bandingkan dengan aslinya sebelum dipakai.
        </p>
      )}
      <ul className="max-h-96 divide-y divide-line overflow-y-auto">
        {outputs.map((file) => (
          <li key={file.id} className="flex items-center gap-1 py-2 pr-3 pl-5">
            <div className="mr-auto min-w-0">
              <p className="truncate font-semibold" title={file.name}>
                {file.name}
              </p>
              <p className="text-sm text-muted">
                {formatSize(file.size_bytes)}
                {file.page_count !== null && ` · ${file.page_count} halaman`}
              </p>
            </div>
            {(isPdf(file.name) || isImage(file.name)) && (
              <button
                type="button"
                onClick={() => setOpened(file)}
                aria-label={`Pratinjau ${file.name}`}
                className={ICON_BUTTON}
              >
                <Eye size={18} aria-hidden />
              </button>
            )}
            <a
              href={downloadUrl(jobId, file.id)}
              download
              aria-label={`Unduh ${file.name}`}
              className={ICON_BUTTON}
            >
              <Download size={18} aria-hidden />
            </a>
          </li>
        ))}
      </ul>
      {opened && (
        <Viewer
          name={opened.name}
          size={opened.size_bytes}
          source={downloadUrl(jobId, opened.id)}
          onClose={() => setOpened(null)}
        />
      )}
    </section>
  );
}
