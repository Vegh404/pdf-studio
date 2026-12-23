import type { OcrReport } from '../../lib/api';
import { useText } from '../../lib/i18n';
import { formatRanges } from './pageRanges';

/** Keyakinan rata-rata di bawah ini berarti banyak kata yang salah. */
const DOUBTFUL = 75;

export function OcrQuality({ report }: { report: OcrReport }) {
  const { ocr } = useText();
  const { confidence, low, empty, kept, straightened } = report;
  const rows = [
    [low, ocr.low],
    [empty, ocr.empty],
    [kept, ocr.kept],
    [straightened, ocr.straightened],
  ] as const;
  const notes = rows.filter(([pages]) => pages.length > 0);
  return (
    <div className="border-b border-line px-5 py-4 text-sm leading-relaxed">
      {confidence !== null && (
        <p className="text-base font-bold">
          {ocr.confidence(confidence)}{' '}
          <span className={confidence < DOUBTFUL ? 'text-organize' : 'text-optimize'}>
            {confidence < DOUBTFUL ? ocr.doubtful : ocr.good}
          </span>
        </p>
      )}
      <p className="text-muted">{ocr.confidenceNote}</p>
      {notes.length > 0 && (
        <ul className="mt-2 list-disc space-y-1 pl-5">
          {notes.map(([pages, text], index) => (
            <li key={index}>{text(formatRanges(pages))}</li>
          ))}
        </ul>
      )}
    </div>
  );
}
