import { useEffect, useId, useRef, useState } from 'react';
import { useText } from '../../lib/i18n';
import { ticks } from './scale';

export interface Series {
  key: string;
  label: string;
  /** Variabel CSS, misalnya `--chart-1`. */
  color: string;
  values: number[];
}

interface Props {
  title: string;
  /** Tanggal ISO `YYYY-MM-DD`, urut dari yang terlama. */
  days: string[];
  series: Series[];
  height?: number;
}

const LEFT = 40;
const RIGHT = 14;
const TOP = 12;
const BOTTOM = 26;

/** Grafik garis per hari dengan satu sumbu. Tabel tersembunyi memuat semua angkanya. */
export function LineChart({ title, days, series, height = 170 }: Props) {
  const t = useText();
  const id = useId();
  const box = useRef<HTMLDivElement>(null);
  const [width, setWidth] = useState(520);
  const [active, setActive] = useState<number | null>(null);

  useEffect(() => {
    const element = box.current;
    if (!element || typeof ResizeObserver === 'undefined') return;
    const observer = new ResizeObserver(([entry]) => {
      if (entry) setWidth(Math.max(220, Math.round(entry.contentRect.width)));
    });
    observer.observe(element);
    return () => observer.disconnect();
  }, []);

  const levels = ticks(Math.max(0, ...series.flatMap(({ values }) => values)));
  const top = levels.at(-1) ?? 1;
  const last = days.length - 1;
  const x = (index: number) => LEFT + (last ? (index / last) * (width - LEFT - RIGHT) : 0);
  const y = (value: number) => TOP + (1 - value / top) * (height - TOP - BOTTOM);
  const base = y(0);
  const line = (values: number[]) =>
    values.map((value, index) => `${index ? 'L' : 'M'}${x(index)} ${y(value)}`).join('');

  const compact = new Intl.NumberFormat(t.locale, { notation: 'compact' });
  const exact = new Intl.NumberFormat(t.locale);
  // Tanggal dari server sudah menurut zona waktunya; tidak boleh digeser lagi oleh browser.
  const format = (options: Intl.DateTimeFormatOptions) => {
    const formatter = new Intl.DateTimeFormat(t.locale, { ...options, timeZone: 'UTC' });
    return (day: string) => formatter.format(new Date(`${day}T00:00:00Z`));
  };
  const short = format(days.length > 7 ? { day: 'numeric', month: 'short' } : { weekday: 'short' });
  const long = format({ weekday: 'long', day: 'numeric', month: 'long' });
  const every = Math.ceil(days.length / Math.max(2, Math.floor((width - LEFT) / 62)));

  const nearest = (clientX: number) => {
    const left = box.current?.getBoundingClientRect().left ?? 0;
    const step = (width - LEFT - RIGHT) / Math.max(1, last);
    return Math.min(last, Math.max(0, Math.round((clientX - left - LEFT) / step)));
  };
  const move = (step: number) =>
    setActive((now) => Math.min(last, Math.max(0, (now ?? last + (step < 0 ? 1 : 0)) + step)));

  return (
    <div>
      {series.length > 1 && (
        <ul className="mb-2 flex flex-wrap gap-x-5 gap-y-1 text-sm text-muted">
          {series.map(({ key, label, color }) => (
            <li key={key} className="flex items-center gap-2">
              <span
                aria-hidden
                className="h-0.5 w-4 rounded-full"
                style={{ background: `var(${color})` }}
              />
              {label}
            </li>
          ))}
        </ul>
      )}
      <div
        ref={box}
        role="group"
        tabIndex={0}
        aria-label={title}
        className="relative touch-pan-y rounded-lg"
        onPointerMove={(event) => setActive(nearest(event.clientX))}
        onPointerLeave={() => setActive(null)}
        onBlur={() => setActive(null)}
        onKeyDown={(event) => {
          if (event.key !== 'ArrowLeft' && event.key !== 'ArrowRight') return;
          event.preventDefault();
          move(event.key === 'ArrowLeft' ? -1 : 1);
        }}
      >
        <svg width={width} height={height} aria-hidden className="block max-w-full">
          <defs>
            <linearGradient id={id} x1="0" y1="0" x2="0" y2="1">
              <stop stopColor={`var(${series[0]?.color})`} stopOpacity="0.32" />
              <stop offset="1" stopColor={`var(${series[0]?.color})`} stopOpacity="0.03" />
            </linearGradient>
          </defs>
          {levels.map((level) => (
            <g key={level}>
              <line x1={LEFT} x2={width - RIGHT} y1={y(level)} y2={y(level)} stroke="var(--line)" />
              <text
                x={LEFT - 8}
                y={y(level) + 4}
                textAnchor="end"
                fontSize="12"
                fill="var(--muted)"
              >
                {compact.format(level)}
              </text>
            </g>
          ))}
          {days.map((day, index) =>
            (last - index) % every === 0 ? (
              <text
                key={day}
                x={x(index)}
                y={height - 6}
                textAnchor={index === last && days.length > 7 ? 'end' : 'middle'}
                fontSize="12"
                fill="var(--muted)"
              >
                {short(day)}
              </text>
            ) : null,
          )}
          {active !== null && (
            <line x1={x(active)} x2={x(active)} y1={TOP} y2={base} stroke="var(--muted)" />
          )}
          {series.length === 1 && series[0] && (
            <path
              d={`${line(series[0].values)}L${x(last)} ${base}L${x(0)} ${base}Z`}
              fill={`url(#${id})`}
            />
          )}
          {series.map(({ key, color, values }) => (
            <g key={key}>
              <path
                d={line(values)}
                fill="none"
                stroke={`var(${color})`}
                strokeWidth="2"
                strokeLinejoin="round"
              />
              {values.map((value, index) =>
                index === active || days.length <= 7 ? (
                  <circle
                    key={days[index]}
                    cx={x(index)}
                    cy={y(value)}
                    r={index === active ? 6 : 4.5}
                    fill={`var(${color})`}
                    stroke="var(--surface)"
                    strokeWidth="2"
                  />
                ) : null,
              )}
            </g>
          ))}
        </svg>
        {active !== null && days[active] && (
          <div
            role="status"
            className="pointer-events-none absolute top-0 z-10 w-max rounded-xl border border-line bg-surface px-3 py-2 text-sm shadow-card"
            style={
              x(active) > width / 2 ? { right: width - x(active) + 12 } : { left: x(active) + 12 }
            }
          >
            <p className="text-xs text-muted">{long(days[active])}</p>
            {series.map(({ key, label, color, values }) => (
              <p key={key} className="flex items-center gap-2">
                <span
                  aria-hidden
                  className="h-0.5 w-3 rounded-full"
                  style={{ background: `var(${color})` }}
                />
                <strong className="tabular-nums">{exact.format(values[active] ?? 0)}</strong>
                <span className="text-muted">{label}</span>
              </p>
            ))}
          </div>
        )}
      </div>
      <table className="sr-only">
        <caption>{title}</caption>
        <thead>
          <tr>
            <th scope="col">{t.stats.day}</th>
            {series.map(({ key, label }) => (
              <th key={key} scope="col">
                {label}
              </th>
            ))}
          </tr>
        </thead>
        <tbody>
          {days.map((day, index) => (
            <tr key={day}>
              <th scope="row">{long(day)}</th>
              {series.map(({ key, values }) => (
                <td key={key}>{exact.format(values[index] ?? 0)}</td>
              ))}
            </tr>
          ))}
        </tbody>
      </table>
    </div>
  );
}
