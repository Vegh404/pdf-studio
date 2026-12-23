import { Link } from 'react-router';
import { useText } from '../lib/i18n';

export function NotFoundPage() {
  const t = useText();
  return (
    <div className="glass mx-auto mt-16 max-w-xl rounded-3xl p-8">
      <h1 className="text-3xl font-extrabold tracking-tight">{t.notFound.title}</h1>
      <p className="mt-3 text-muted">{t.notFound.body}</p>
      <Link to="/" className="mt-6 inline-block font-bold text-brand underline underline-offset-4">
        {t.notFound.back}
      </Link>
    </div>
  );
}
