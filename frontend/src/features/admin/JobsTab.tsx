import { useState } from 'react';
import { useText } from '../../lib/i18n';
import { useAdminText } from '../../lib/i18n/admin';
import { useLanguage } from '../../lib/i18n';
import { useTools } from '../tools/useTools';
import { formatSize } from '../upload/files';
import type { JobRow, Page } from './api';
import {
  Empty,
  Field,
  Loaded,
  Pager,
  Select,
  Table,
  useAdminData,
  useDateTime,
  useToolName,
} from './parts';

const NO_FILTER = { state: '', tool: '', from: '', to: '' };

export function JobsTab() {
  const t = useText();
  const a = useAdminText();
  const language = useLanguage();
  const tools = useTools().data?.tools ?? [];
  const toolName = useToolName();
  const dateTime = useDateTime();
  const [filter, setFilter] = useState(NO_FILTER);
  const [page, setPage] = useState(1);

  const chosen = Object.entries(filter).filter(([, value]) => value);
  const search = new URLSearchParams([...chosen, ['page', String(page)]]);
  const query = useAdminData<Page<JobRow>>(`/jobs?${search}`, 15_000);
  const change = (part: Partial<typeof filter>) => {
    setFilter({ ...filter, ...part });
    setPage(1);
  };
  const states: Record<string, string> = a.states;

  return (
    <div className="space-y-4">
      <div className="glass grid items-end gap-3 rounded-2xl p-4 sm:grid-cols-2 lg:grid-cols-5">
        <Select
          label={a.filters.state}
          value={filter.state}
          options={Object.entries(a.states).map(([value, label]) => ({ value, label }))}
          onChange={(state) => change({ state })}
        />
        <Select
          label={a.filters.tool}
          value={filter.tool}
          options={tools.map(({ id, name }) => ({ value: id, label: name[language] }))}
          onChange={(tool) => change({ tool })}
        />
        <Field
          label={a.filters.from}
          type="date"
          value={filter.from}
          max={filter.to || undefined}
          onChange={(event) => change({ from: event.target.value })}
        />
        <Field
          label={a.filters.to}
          type="date"
          value={filter.to}
          min={filter.from || undefined}
          onChange={(event) => change({ to: event.target.value })}
        />
        <button
          type="button"
          disabled={chosen.length === 0}
          onClick={() => change(NO_FILTER)}
          className="h-11 cursor-pointer rounded-xl border border-line px-4 font-semibold disabled:cursor-not-allowed disabled:opacity-50"
        >
          {a.filters.clear}
        </button>
      </div>
      <Loaded query={query}>
        {(data) => (
          <>
            {data.items.length === 0 ? (
              <Empty>{a.noJobs}</Empty>
            ) : (
              <Table
                label={a.tabs.jobs}
                columns={[
                  a.columns.created,
                  a.columns.tool,
                  a.columns.state,
                  a.columns.files,
                  a.columns.duration,
                  a.columns.storage,
                  a.columns.id,
                ]}
                rows={data.items.map((job) => ({
                  key: job.id,
                  cells: [
                    dateTime(job.created_at),
                    toolName(job.tool),
                    <>
                      <span className={job.state === 'failed' ? 'font-bold text-danger' : ''}>
                        {states[job.state] ?? job.state}
                      </span>
                      {job.error_code && (
                        <code className="ml-2 text-xs text-muted">{job.error_code}</code>
                      )}
                    </>,
                    job.files > 0 ? `${job.files} · ${formatSize(job.bytes, t)}` : '–',
                    job.duration_ms === null
                      ? '–'
                      : a.seconds(
                          (job.duration_ms / 1000).toLocaleString(t.locale, {
                            maximumFractionDigits: 1,
                          }),
                        ),
                    job.cleaned_at ? a.cleaned : a.stored,
                    <code title={job.id}>{job.id.slice(0, 8)}</code>,
                  ],
                }))}
              />
            )}
            <Pager page={page} data={data} onChange={setPage} />
          </>
        )}
      </Loaded>
      <p className="text-sm">{a.privacyNote}</p>
    </div>
  );
}
