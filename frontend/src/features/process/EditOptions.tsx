import { lazy, Suspense, useState } from 'react';
import { errorMessage } from '../../lib/api';
import { useText, type Message } from '../../lib/i18n';
import type { Size } from '../editor/geometry';
import { useEditor, type EditorMode } from '../editor/useEditor';
import type { PdfDocument } from '../pdf/pdf';
import { Notes } from './Notes';
import type { OptionsProps } from './ProcessPanel';
import { RunButton } from './RunButton';
import { WithPages } from './WithPages';

const EditorDialog = lazy(async () => ({
  default: (await import('../editor/EditorDialog')).EditorDialog,
}));

export const EditOptions = (props: OptionsProps) => <Editing {...props} mode="edit" />;
export const SignOptions = (props: OptionsProps) => <Editing {...props} mode="sign" />;

function Editing({ pdf, jobId, ...rest }: OptionsProps & { mode: EditorMode }) {
  return (
    <WithPages pdf={jobId ? pdf : null}>
      {(ready, sizes) => <Workspace {...rest} pdf={ready} jobId={jobId ?? ''} sizes={sizes} />}
    </WithPages>
  );
}

type WorkspaceProps = OptionsProps & {
  mode: EditorMode;
  pdf: PdfDocument;
  jobId: string;
  sizes: Size[];
};

function Workspace({
  mode,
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
  const words = mode === 'sign' ? t.sign : t.editor;
  const editor = useEditor(mode, sizes, jobId, completed);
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
      <h2 className="font-bold">{words.intro}</h2>
      <Notes title={t.office.notesTitle} items={words.notes} />
      {editor.unsaved && !disabled && (
        <p role="status" className="mt-4 font-semibold">
          {t.editor.unsaved}
        </p>
      )}
      <RunButton disabled={disabled} onClick={() => setOpen(true)}>
        {editor.changed ? words.resume : words.open}
      </RunButton>
      {open && (
        <Suspense fallback={null}>
          <EditorDialog
            mode={mode}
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
