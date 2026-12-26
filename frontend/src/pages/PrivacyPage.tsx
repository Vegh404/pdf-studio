import { useRetention, useTools } from '../features/tools/useTools';
import { useText } from '../lib/i18n';

export function PrivacyPage() {
  const t = useText();
  const minutes = useRetention();
  const assistant = useTools().data?.assistant;
  const rules = assistant ? [...t.privacy.rules, t.privacy.assistant] : t.privacy.rules;
  return (
    <article className="glass mx-auto mt-10 max-w-3xl rounded-3xl p-6 sm:p-10">
      <h1 className="text-3xl font-extrabold tracking-tight sm:text-4xl">{t.layout.privacyLong}</h1>
      <p className="mt-4 leading-relaxed text-muted">{t.privacy.intro(minutes)}</p>
      <dl className="mt-10 space-y-8">
        {rules.map(({ title, body }) => (
          <div key={title}>
            <dt className="text-lg font-bold">{title}</dt>
            <dd className="mt-2 leading-relaxed text-muted">{body}</dd>
          </div>
        ))}
      </dl>
    </article>
  );
}
