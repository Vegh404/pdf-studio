import { useQuery } from '@tanstack/react-query';
import { ChartNoAxesColumn, CircleCheckBig, FileText, RefreshCw, SquarePen } from 'lucide-react';
import type { CSSProperties } from 'react';
import { Card } from '../../components/Card';
import { LineChart } from '../../components/charts/LineChart';
import { apiGet, type Stats } from '../../lib/api';
import { useText } from '../../lib/i18n';

export function UsageStats() {
  const t = useText();
  const { data, error } = useQuery({
    queryKey: ['stats'],
    queryFn: ({ signal }) => apiGet<Stats>('/stats', signal),
  });
  const number = new Intl.NumberFormat(t.locale, { notation: 'compact', maximumFractionDigits: 1 });
  const percent = new Intl.NumberFormat(t.locale, { style: 'percent' });
  const count = (value: number | undefined) => (value === undefined ? '–' : number.format(value));
  const rate = data?.success_rate ?? null;
  const tiles = [
    { label: t.stats.files, value: count(data?.files), icon: FileText, tone: '--convert' },
    {
      label: t.stats.conversions,
      value: count(data?.conversions),
      icon: RefreshCw,
      tone: '--edit',
    },
    { label: t.stats.edits, value: count(data?.edits), icon: SquarePen, tone: '--organize' },
    {
      label: t.stats.success,
      value: rate === null ? '–' : percent.format(rate),
      icon: CircleCheckBig,
      tone: '--optimize',
    },
  ];
  return (
    <Card
      title={t.stats.title}
      icon={ChartNoAxesColumn}
      aside={<span className="text-sm text-muted">{t.stats.period}</span>}
    >
      {error ? (
        <p role="alert" className="text-muted">
          {t.stats.failed}
        </p>
      ) : (
        <>
          <dl className="mb-4 grid grid-cols-2 gap-2.5 sm:grid-cols-4">
            {tiles.map(({ label, value, icon: Icon, tone }) => (
              <div
                key={label}
                className="flex flex-col items-center rounded-2xl px-1 py-2.5 text-center"
                style={
                  {
                    background: `color-mix(in srgb, var(${tone}) 13%, var(--surface))`,
                  } as CSSProperties
                }
              >
                <Icon size={18} aria-hidden style={{ color: `var(${tone})` }} />
                <dt className="order-last text-xs text-muted">{label}</dt>
                <dd className="text-xl font-extrabold">{value}</dd>
              </div>
            ))}
          </dl>
          {data && data.files === 0 ? (
            <p className="grid min-h-36 place-items-center text-center text-muted">
              {t.stats.empty}
            </p>
          ) : (
            <div className="min-h-42">
              {data && (
                <LineChart
                  title={t.stats.chart}
                  days={data.days.map(({ date }) => date)}
                  series={[
                    {
                      key: 'files',
                      label: t.stats.files,
                      color: '--chart-1',
                      values: data.days.map(({ files }) => files),
                    },
                  ]}
                />
              )}
            </div>
          )}
        </>
      )}
    </Card>
  );
}
