import { useState } from 'react';
import { useAdminText } from '../../lib/i18n/admin';
import type { Errors } from './api';
import {
  Empty,
  Loaded,
  PeriodPicker,
  Table,
  useAdminData,
  useDateTime,
  useToolName,
} from './parts';

export function ErrorsTab() {
  const a = useAdminText();
  const toolName = useToolName();
  const dateTime = useDateTime();
  const [days, setDays] = useState(7);
  const query = useAdminData<Errors>(`/errors?days=${days}`);
  return (
    <div className="space-y-5">
      <PeriodPicker value={days} onChange={setDays} />
      <Loaded query={query}>
        {({ processing, cleanup }) => (
          <div className="space-y-8">
            <section>
              <h2 className="mb-3 text-lg font-bold">{a.processingErrors}</h2>
              {processing.length === 0 ? (
                <Empty>{a.noErrors}</Empty>
              ) : (
                <Table
                  label={a.processingErrors}
                  columns={[a.columns.code, a.columns.tool, a.columns.count, a.columns.last]}
                  rows={processing.map(({ code, tool, count, last_at }) => ({
                    key: `${code}-${tool}`,
                    cells: [<code>{code}</code>, toolName(tool), count, dateTime(last_at)],
                  }))}
                />
              )}
            </section>
            <section>
              <h2 className="mb-3 text-lg font-bold">{a.cleanupErrors}</h2>
              {cleanup.length === 0 ? (
                <Empty>{a.noCleanupErrors}</Empty>
              ) : (
                <Table
                  label={a.cleanupErrors}
                  columns={[a.columns.id, a.columns.attempts, a.columns.detail, a.columns.next]}
                  rows={cleanup.map(({ job_id, attempts, detail, next_attempt_at }) => ({
                    key: job_id,
                    cells: [
                      <code title={job_id}>{job_id.slice(0, 8)}</code>,
                      attempts,
                      detail ?? '–',
                      next_attempt_at ? dateTime(next_attempt_at) : '–',
                    ],
                  }))}
                />
              )}
            </section>
          </div>
        )}
      </Loaded>
    </div>
  );
}
