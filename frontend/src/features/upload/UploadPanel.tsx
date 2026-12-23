import { SortableArea, SortableItem } from '../../components/Sortable';
import { downloadUrl, type Limits, type Tool } from '../../lib/api';
import { useText } from '../../lib/i18n';
import { ProcessPanel } from '../process/ProcessPanel';
import { Results } from '../process/Results';
import { useProcess } from '../process/useProcess';
import { Countdown } from './Countdown';
import { Dropzone } from './Dropzone';
import { FileRow } from './FileRow';
import { acceptedExtensions, formatSize, maxFiles } from './files';
import { useUploadJob, type UploadItem } from './useUploadJob';

export function UploadPanel({ tool, limits }: { tool: Tool; limits: Limits }) {
  const t = useText();
  const job = useUploadJob(tool, limits);
  const process = useProcess(job.jobId);
  const extensions = acceptedExtensions(tool);
  const max = maxFiles(tool, limits);
  const full = job.items.filter((item) => item.state !== 'failed').length >= max;
  const hint = t.upload.hint(extensions.join(', '), formatSize(limits.max_upload_bytes, t), max);

  const sourceOf = (item: UploadItem) => {
    if (item.state !== 'done' || !item.name.toLowerCase().endsWith('.pdf')) return null;
    if (item.file) return item.file;
    return job.jobId && item.fileId ? downloadUrl(job.jobId, item.fileId) : null;
  };
  const sortable =
    tool.status === 'available' && tool.multiple && job.items.length > 1 && !process.busy;

  return (
    <div>
      {job.expired && (
        <p role="alert" className="mb-4 rounded-2xl border border-line bg-surface p-5">
          <strong>{t.upload.expiredTitle}</strong> {t.upload.expiredBody}
        </p>
      )}
      <Dropzone
        accept={extensions}
        multiple={max > 1}
        hint={hint}
        disabled={full || job.settling || process.busy}
        onFiles={job.add}
      />
      {full && max === 1 && <p className="mt-3 text-sm text-muted">{t.upload.singleFile}</p>}
      {job.notice && (
        <p role="alert" className="mt-4 font-semibold text-organize">
          {job.notice(t)}
        </p>
      )}

      {job.items.length > 0 && (
        <section
          aria-labelledby="daftar-file"
          className="mt-6 rounded-2xl border border-line bg-surface shadow-card"
        >
          <div className="flex flex-wrap items-center justify-between gap-x-4 gap-y-1 border-b border-line px-5 py-3">
            <h2 id="daftar-file" className="font-bold">
              {t.upload.yourFiles}
            </h2>
            <button
              type="button"
              disabled={job.settling}
              onClick={() => void job.reset()}
              className="min-h-11 cursor-pointer text-sm font-bold text-organize hover:underline disabled:cursor-not-allowed disabled:opacity-50"
            >
              {t.upload.clear}
            </button>
          </div>
          <SortableArea ids={job.items.map(({ key }) => key)} onMove={job.move}>
            <ul className="divide-y divide-line">
              {job.items.map((item) => (
                <SortableItem
                  key={item.key}
                  id={item.key}
                  label={item.name}
                  disabled={!sortable}
                  className=""
                >
                  {(handle) => (
                    <FileRow
                      item={item}
                      jobId={job.jobId}
                      source={sourceOf(item)}
                      handle={handle}
                      disabled={process.busy}
                      onRemove={() => void job.remove(item)}
                    />
                  )}
                </SortableItem>
              ))}
            </ul>
          </SortableArea>
        </section>
      )}

      {tool.status === 'available' && (
        <ProcessPanel
          toolId={tool.id}
          jobId={job.jobId}
          limits={limits}
          items={job.items}
          sourceOf={sourceOf}
          busy={process.busy}
          queued={process.queued}
          progress={process.progress}
          error={process.error}
          completed={process.completed}
          onRun={process.start}
        />
      )}
      {job.jobId && !process.busy && (
        <Results
          toolId={tool.id}
          jobId={job.jobId}
          files={process.results}
          report={process.report}
        />
      )}

      <p className="mt-4 leading-relaxed text-muted">
        {job.deadline === null ? (
          t.upload.autoDelete(limits.retention_minutes)
        ) : (
          <>
            {t.upload.countdown[0]}
            <Countdown deadline={job.deadline} onExpire={job.expire} />
            {t.upload.countdown[1]}
          </>
        )}
      </p>
    </div>
  );
}
