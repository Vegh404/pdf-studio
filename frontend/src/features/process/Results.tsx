import { Download, Eye } from 'lucide-react';
import { useState } from 'react';
import { downloadUrl, type JobFile, type OcrReport } from '../../lib/api';
import { useText } from '../../lib/i18n';
import { ImageViewer } from '../pdf/ImageViewer';
import { PdfViewer } from '../pdf/PdfViewer';
import { formatSize, isImage, isPdf } from '../upload/files';
import { OcrQuality } from './OcrQuality';
import { RepairReport } from './RepairReport';

interface Props {
  toolId: string;
  jobId: string;
  files: JobFile[];
  report: OcrReport | null;
}

const ICON_BUTTON =
  'grid size-11 shrink-0 cursor-pointer place-items-center rounded-lg text-muted transition-colors hover:text-ink';

function Savings({ before, after }: { before: number; after: number }) {
  const t = useText();
  const percent = new Intl.NumberFormat(t.locale, { style: 'percent', maximumFractionDigits: 1 });
  const rows = [
    [t.results.before, formatSize(before, t)],
    [t.results.after, formatSize(after, t)],
    [t.results.saved, percent.format(1 - after / before)],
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

export function Results({ toolId, jobId, files, report }: Props) {
  const t = useText();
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
          {outputs.length > 1 ? t.results.readyCount(outputs.length) : t.results.ready}
        </h2>
        <a href={downloadUrl(jobId, main.id)} download={main.name} className="button-main">
          <Download size={18} aria-hidden />
          {archive ? t.results.downloadAll : t.results.download}
        </a>
      </div>
      {toolId === 'compress' && input && (
        <Savings before={input.size_bytes} after={first.size_bytes} />
      )}
      {report &&
        (toolId === 'repair' ? <RepairReport report={report} /> : <OcrQuality report={report} />)}
      {toolId === 'lock' && (
        <p className="border-b border-line px-5 py-3 text-sm leading-relaxed text-muted">
          {t.password.locked}
        </p>
      )}
      {rebuilt && (
        <p className="border-b border-line px-5 py-3 text-sm leading-relaxed text-muted">
          {t.results.rebuilt(rebuilt)}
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
                {formatSize(file.size_bytes, t)}
                {file.page_count !== null && ` · ${t.common.pages(file.page_count)}`}
              </p>
            </div>
            {/* Hasil yang dikunci tidak bisa dibuka pratinjau tanpa password. */}
            {toolId !== 'lock' && (isPdf(file.name) || isImage(file.name)) && (
              <button
                type="button"
                onClick={() => setOpened(file)}
                aria-label={t.common.preview(file.name)}
                className={ICON_BUTTON}
              >
                <Eye size={18} aria-hidden />
              </button>
            )}
            <a
              href={downloadUrl(jobId, file.id)}
              download={file.name}
              aria-label={t.common.download(file.name)}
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
