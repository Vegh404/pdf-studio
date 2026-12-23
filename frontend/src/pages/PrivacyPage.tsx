import { useText } from '../lib/i18n';

export function PrivacyPage() {
  const t = useText();
  return (
    <article className="max-w-2xl pt-12">
      <h1 className="text-3xl font-extrabold tracking-tight sm:text-4xl">{t.layout.privacyLong}</h1>
      <p className="mt-4 leading-relaxed text-muted">{t.privacy.intro}</p>
      <dl className="mt-10 space-y-8">
        {t.privacy.rules.map(({ title, body }) => (
          <div key={title}>
            <dt className="text-lg font-bold">{title}</dt>
            <dd className="mt-2 leading-relaxed text-muted">{body}</dd>
          </div>
        ))}
      </dl>
    </article>
  );
}
