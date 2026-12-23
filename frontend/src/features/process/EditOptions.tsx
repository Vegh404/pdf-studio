import { lazy, Suspense, useEffect, useState } from 'react';
import { errorMessage } from '../../lib/api';
import { useText, type Message } from '../../lib/i18n';
import type { Size } from '../editor/geometry';
import { useEditor } from '../editor/useEditor';
import type { PdfDocument } from '../pdf/pdf';
import { Notes } from './Notes';
import type { OptionsProps } from './ProcessPanel';
import { RunButton } from './RunButton';

const EditorDialog = lazy(async () => ({
  default: (await import('../editor/EditorDialog')).EditorDialog,
}));

async function readSizes(pdf: PdfDocument): Promise<Size[]> {
  const sizes: Size[] = [];
  for (let page = 1; page <= pdf.numPages; page += 1) {
    const { width, height } = (await pdf.getPage(page)).getViewport({ scale: 1 });
    sizes.push({ width, height });
  }
  return sizes;
}

export function EditOptions({ pdf, jobId, ...rest }: OptionsProps) {
  const t = useText();
  const [sizes, setSizes] = useState<Size[] | null>(null);
  const [failed, setFailed] = useState(false);

  useEffect(() => {
    if (!pdf) return;
    let active = true;
    readSizes(pdf).then(
      (found) => active && setSizes(found),
      () => active && setFailed(true),
    );
    return () => {
      active = false;
    };
  }, [pdf]);

  if (failed) {
    return (
      <p role="alert" className="font-semibold text-organize">
        {t.viewer.broken}
      </p>
    );
  }
  if (!pdf || !sizes || !jobId) {
    return (
      <p role="status" className="text-muted">
        {t.process.reading}
      </p>
    );
  }
  return <Workspace {...rest} pdf={pdf} jobId={jobId} sizes={sizes} />;
}

type WorkspaceProps = OptionsProps & { pdf: PdfDocument; jobId: string; sizes: Size[] };

function Workspace({
  pdf,
  name,
  jobId,
  sizes,
  limits,
  disabled,
  completed,
  onRun,
}: WorkspaceProps) {
  const t = useText();
  const editor = useEditor(sizes, jobId, completed);
  const [open, setOpen] = useState(false);
  const [saving, setSaving] = useState(false);
  const [error, setError] = useState<Message | null>(null);

  const save = async () => {
    setSaving(true);
    setError(null);
    try {
      onRun(await editor.save());
      setOpen(false);
    } catch (failure) {
      setError(() => errorMessage(failure));
    } finally {
      setSaving(false);
    }
  };

  return (
    <>
      <h2 className="font-bold">{t.editor.intro}</h2>
      <Notes title={t.office.notesTitle} items={t.editor.notes} />
      {editor.unsaved && !disabled && (
        <p role="status" className="mt-4 font-semibold">
          {t.editor.unsaved}
        </p>
      )}
      <RunButton disabled={disabled} onClick={() => setOpen(true)}>
        {editor.changed ? t.editor.resume : t.editor.open}
      </RunButton>
      {open && (
        <Suspense fallback={null}>
          <EditorDialog
            name={name}
            pdf={pdf}
            editor={editor}
            maxImageBytes={limits.max_upload_bytes}
            saving={saving || disabled}
            error={error}
            onSave={() => void save()}
            onClose={() => setOpen(false)}
          />
        </Suspense>
      )}
    </>
  );
}
