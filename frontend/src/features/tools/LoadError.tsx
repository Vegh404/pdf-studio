import { useText } from '../../lib/i18n';

interface Props {
  message: string;
  retrying: boolean;
  onRetry: () => void;
}

export function LoadError({ message, retrying, onRetry }: Props) {
  const t = useText();
  return (
    <div role="alert" className="mt-10 rounded-2xl border border-line bg-surface p-6">
      <h2 className="font-bold">{t.tools.loadFailed}</h2>
      <p className="mt-1 text-muted">{message}</p>
      <button
        type="button"
        onClick={onRetry}
        disabled={retrying}
        className="mt-4 min-h-11 cursor-pointer rounded-xl bg-brand px-5 font-bold text-on-brand disabled:cursor-default disabled:opacity-60"
      >
        {retrying ? t.tools.loading : t.tools.retry}
      </button>
    </div>
  );
}
