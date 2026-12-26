import type { OcrReport } from '../../lib/api';
import { useText } from '../../lib/i18n';
import { formatRanges } from './pageRanges';

/** Halaman yang kosong bisa berarti isinya memang sudah hilang, jadi selalu disebutkan. */
export function RepairReport({ report: { pages, empty } }: { report: OcrReport }) {
  const { repair } = useText();
  return (
    <div className="border-b border-line px-5 py-4 text-sm leading-relaxed">
      <p className="text-base font-bold">{repair.saved(pages - empty.length, pages)}</p>
      {empty.length > 0 && <p className="text-danger">{repair.empty(formatRanges(empty))}</p>}
      <p className="text-muted">{repair.check}</p>
    </div>
  );
}
