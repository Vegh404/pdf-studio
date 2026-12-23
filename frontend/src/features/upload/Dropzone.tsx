import { Upload } from 'lucide-react';
import { useRef, useState, type DragEvent } from 'react';
import { useText } from '../../lib/i18n';

interface Props {
  accept: string[];
  multiple: boolean;
  hint: string;
  disabled: boolean;
  onFiles: (files: File[]) => void;
}

export function Dropzone({ accept, multiple, hint, disabled, onFiles }: Props) {
  const t = useText();
  const input = useRef<HTMLInputElement>(null);
  const [over, setOver] = useState(false);

  const drop = (event: DragEvent) => {
    event.preventDefault();
    setOver(false);
    const files = [...event.dataTransfer.files];
    if (!disabled && files.length > 0) onFiles(files);
  };

  return (
    <div
      onDragOver={(event) => {
        event.preventDefault();
        setOver(!disabled);
      }}
      onDragLeave={(event) => {
        if (!event.currentTarget.contains(event.relatedTarget as Node | null)) setOver(false);
      }}
      onDrop={drop}
      className={`flex flex-col items-center rounded-3xl border-2 border-dashed px-6 py-12 text-center transition-colors ${
        over ? 'border-brand bg-brand/10' : 'border-line bg-surface'
      }`}
    >
      <Upload size={32} aria-hidden className="text-brand" />
      <p className="mt-4 text-lg font-bold">{over ? t.upload.release : t.upload.drop}</p>
      <p id="batas-file" className="mt-1 text-sm text-muted">
        {hint}
      </p>
      <button
        type="button"
        disabled={disabled}
        aria-describedby="batas-file"
        onClick={() => input.current?.click()}
        className="mt-6 min-h-12 cursor-pointer rounded-xl bg-brand px-6 font-bold text-on-brand disabled:cursor-not-allowed disabled:opacity-50"
      >
        {t.upload.choose}
      </button>
      <input
        ref={input}
        type="file"
        hidden
        data-testid="file-input"
        accept={accept.join(',')}
        multiple={multiple}
        onChange={(event) => {
          // Jendela pemilih file bisa sudah terbuka sebelum area ini dinonaktifkan.
          if (!disabled) onFiles([...(event.target.files ?? [])]);
          // Memungkinkan file yang sama dipilih lagi setelah dihapus.
          event.target.value = '';
        }}
      />
    </div>
  );
}
