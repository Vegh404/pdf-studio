import { Activity, ChartNoAxesColumn, Server } from 'lucide-react';
import { useState } from 'react';
import { Card } from '../../components/Card';
import { LineChart } from '../../components/charts/LineChart';
import { useText } from '../../lib/i18n';
import { useAdminText } from '../../lib/i18n/admin';
import { formatSize } from '../upload/files';
import type { Health, Overview } from './api';
import { Loaded, PeriodPicker, useAdminData, useToolName } from './parts';

const TONES: Record<Health, string> = {
  up: 'bg-organize/15 text-organize',
  degraded: 'bg-warn/20 text-ink',
  down: 'bg-danger/15 text-danger',
};

export function OverviewTab() {
  const t = useText();
  const a = useAdminText();
  const toolName = useToolName();
  const [days, setDays] = useState(7);
  const query = useAdminData<Overview>(`/overview?days=${days}`, 15_000);
  const number = (value: number) => value.toLocaleString(t.locale);

  return (
    <div className="space-y-5">
      <PeriodPicker value={days} onChange={setDays} />
      <Loaded query={query}>
        {({ usage, now, storage_bytes, cleanup, processing, ocr_languages }) => {
          const { totals } = usage;
          const tiles = [
            { label: a.totals.jobs, value: totals.jobs },
            { label: a.totals.completed, value: totals.completed },
            { label: a.totals.failed, value: totals.failed },
            { label: a.totals.processing, value: now.processing, note: a.queued(now.queued) },
            { label: a.totals.expired, value: totals.expired },
            { label: a.totals.cancelled, value: totals.cancelled },
          ];
          const most = Math.max(1, ...usage.tools.map(({ jobs }) => jobs));
          const health = { up: a.up, degraded: a.degraded, down: a.down };
          const cleanupText = {
            up: a.cleanupUp,
            degraded: a.cleanupDegraded,
            down: a.cleanupDown,
          };
          const system: { label: string; detail: string; status?: Health }[] = [
            {
              label: a.system.database,
              detail: a.databaseDetail(now.database_version, formatSize(now.database_bytes, t)),
              status: 'up',
            },
            {
              label: a.system.processing,
              detail: processing === 'up' ? a.processingUp : a.processingDown,
              status: processing,
            },
            { label: a.system.cleanup, detail: cleanupText[cleanup], status: cleanup },
            {
              label: a.system.storage,
              detail: `${formatSize(storage_bytes, t)} · ${a.storageDetail(now.stored)}`,
            },
            { label: a.system.ocr, detail: ocr_languages.join(', ') || a.ocrNone },
          ];
          return (
            <div className="space-y-5">
              <dl className="grid grid-cols-2 gap-3 sm:grid-cols-3 xl:grid-cols-6">
                {tiles.map(({ label, value, note }) => (
                  <div key={label} className="glass flex flex-col rounded-2xl p-4">
                    <dt className="text-sm text-muted">{label}</dt>
                    <dd className="mt-1 text-3xl font-extrabold">{number(value)}</dd>
                    {note && <dd className="text-xs text-muted">{note}</dd>}
                  </div>
                ))}
              </dl>
              <div className="grid items-start gap-5 lg:grid-cols-[3fr_2fr]">
                <Card title={a.activityChart} icon={Activity}>
                  {totals.completed + totals.failed === 0 ? (
                    <p className="grid min-h-56 place-items-center text-muted">{a.noData}</p>
                  ) : (
                    <LineChart
                      title={a.activityChart}
                      height={240}
                      days={usage.days.map(({ date }) => date)}
                      series={[
                        {
                          key: 'completed',
                          label: a.totals.completed,
                          color: '--chart-1',
                          values: usage.days.map(({ completed }) => completed),
                        },
                        {
                          key: 'failed',
                          label: a.totals.failed,
                          color: '--chart-2',
                          values: usage.days.map(({ failed }) => failed),
                        },
                      ]}
                    />
                  )}
                </Card>
                <Card title={a.toolsChart} icon={ChartNoAxesColumn}>
                  {usage.tools.length === 0 ? (
                    <p className="grid min-h-56 place-items-center text-muted">{a.noData}</p>
                  ) : (
                    <ul className="space-y-2.5">
                      {usage.tools.map(({ tool, jobs }) => (
                        <li key={tool} className="text-sm">
                          <div className="flex justify-between gap-3">
                            <span>{toolName(tool)}</span>
                            <strong className="tabular-nums">{number(jobs)}</strong>
                          </div>
                          <div
                            aria-hidden
                            className="mt-1 h-2 rounded-r-sm"
                            style={{
                              background: 'var(--chart-1)',
                              width: `${(jobs / most) * 100}%`,
                            }}
                          />
                        </li>
                      ))}
                    </ul>
                  )}
                </Card>
              </div>
              <Card title={a.systemTitle} icon={Server}>
                <dl className="divide-y divide-line">
                  {system.map(({ label, detail, status }) => (
                    <div key={label} className="flex flex-wrap items-center gap-x-4 gap-y-1 py-3">
                      <dt className="w-64 font-semibold">{label}</dt>
                      <dd className="mr-auto text-muted">{detail}</dd>
                      {status && (
                        <dd className={`rounded-full px-3 py-1 text-sm font-bold ${TONES[status]}`}>
                          {health[status]}
                        </dd>
                      )}
                    </div>
                  ))}
                </dl>
              </Card>
            </div>
          );
        }}
      </Loaded>
    </div>
  );
}
