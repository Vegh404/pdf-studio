import { useQueries, type UseQueryOptions } from '@tanstack/react-query';
import { ArrowRight, Clock, Download } from 'lucide-react';
import { useEffect, useState } from 'react';
import { Link } from 'react-router';
import doc from '../../assets/icons/file-doc.svg';
import pdf from '../../assets/icons/file-pdf.svg';
import ppt from '../../assets/icons/file-ppt.svg';
import xls from '../../assets/icons/file-xls.svg';
import { Card } from '../../components/Card';
import { ApiError, downloadUrl, getJob, type JobDetail } from '../../lib/api';
import { useText } from '../../lib/i18n';
import { useTools } from '../tools/useTools';
import { ENDED, recall } from '../upload/session';

const ICONS: Record<string, string> = { docx: doc, xlsx: xls, pptx: ppt };
const iconOf = (name: string) => ICONS[name.split('.').at(-1)?.toLowerCase() ?? ''] ?? pdf;
const MAX_ROWS = 5;
const isWorking = (status?: string) => status === 'queued' || status === 'processing';

interface Snapshot extends JobDetail {
  toolId: string;
  /** Batas akses menurut jam perangkat. */
  deadline: number;
}

async function load(toolId: string, jobId: string): Promise<Snapshot | null> {
  try {
    const detail = await getJob(jobId);
    const { expires_at, server_time } = detail.job;
    if (!expires_at) return null;
    const left = Date.parse(expires_at) - Date.parse(server_time);
    return { ...detail, toolId, deadline: Date.now() + left };
  } catch (error) {
    if (error instanceof ApiError && ENDED.has(error.code)) return null;
    throw error;
  }
}

/** Dokumen milik tab ini. ID job tidak disimpan lebih lama, supaya aman di komputer bersama. */
export function RecentDocuments() {
  const t = useText();
  const { data } = useTools();
  const saved = (data?.tools ?? []).flatMap(({ id }) => {
    const jobId = recall(id);
    return jobId ? [{ id, jobId }] : [];
  });
  const jobs = useQueries({
    queries: saved.map(({ id, jobId }): UseQueryOptions<Snapshot | null> => ({
      queryKey: ['recent', id, jobId],
      queryFn: () => load(id, jobId),
      staleTime: 0,
      gcTime: 0,
      retry: false,
      refetchInterval: ({ state }) => (isWorking(state.data?.job.status) ? 2_000 : false),
    })),
  });

  const [now, setNow] = useState(() => Date.now());
  useEffect(() => {
    const timer = setInterval(() => setNow(Date.now()), 10_000);
    return () => clearInterval(timer);
  }, []);

  const rows = jobs
    .flatMap(({ data: job }) => (job && job.deadline > now ? [job] : []))
    .sort((a, b) => b.deadline - a.deadline)
    .slice(0, MAX_ROWS)
    .flatMap(({ job, files, toolId, deadline }) => {
      const result =
        files.find(({ role }) => role === 'archive') ?? files.find(({ role }) => role === 'output');
      const file = result ?? files.find(({ role }) => role === 'input');
      if (!file) return [];
      return [
        { file, working: isWorking(job.status), done: result !== undefined, job, toolId, deadline },
      ];
    });

  return (
    <Card title={t.recent.title} icon={Clock}>
      {rows.length === 0 ? (
        <p className="grid min-h-44 place-items-center text-center leading-relaxed text-muted">
          {jobs.some(({ isError }) => isError) ? t.recent.failed : t.recent.empty}
        </p>
      ) : (
        <>
          <ul className="divide-y divide-line">
            {rows.map(({ file, working, done, job, toolId, deadline }) => (
              <li key={job.id} className="flex items-center gap-3 py-2">
                <img src={iconOf(file.name)} alt="" className="size-8 shrink-0" />
                <div className="mr-auto min-w-0">
                  <p className="truncate font-semibold" title={file.name}>
                    {file.name}
                  </p>
                  {working && <p className="text-xs text-muted">{t.recent.working}</p>}
                </div>
                <span className="shrink-0 rounded-full bg-organize/15 px-2.5 py-1 text-xs font-bold text-organize">
                  {t.recent.left(Math.max(1, Math.round((deadline - now) / 60_000)))}
                </span>
                {done ? (
                  <a
                    href={downloadUrl(job.id, file.id)}
                    download={file.name}
                    aria-label={t.common.download(file.name)}
                    className="grid size-11 shrink-0 place-items-center rounded-full border border-line hover:bg-brand/10"
                  >
                    <Download size={17} aria-hidden />
                  </a>
                ) : (
                  <Link
                    to={`/tools/${toolId}`}
                    aria-label={t.recent.resume(file.name)}
                    className="grid size-11 shrink-0 place-items-center rounded-full border border-line hover:bg-brand/10"
                  >
                    <ArrowRight size={17} aria-hidden />
                  </Link>
                )}
              </li>
            ))}
          </ul>
          <p className="mt-3 text-xs text-muted">{t.recent.note}</p>
        </>
      )}
    </Card>
  );
}
