import { Search } from 'lucide-react';
import { useState } from 'react';
import { useSearchParams } from 'react-router';
import { SceneBanner } from '../components/Scene';
import { CATEGORY_ORDER } from '../features/tools/categories';
import { LoadError } from '../features/tools/LoadError';
import { ToolCard } from '../features/tools/ToolCard';
import { useTools } from '../features/tools/useTools';
import { errorMessage } from '../lib/api';
import { useLanguage, useText } from '../lib/i18n';

export function ToolsPage() {
  const t = useText();
  const language = useLanguage();
  const { data, error, isPending, isFetching, refetch } = useTools();
  const [query, setQuery] = useState('');
  const [params, setParams] = useSearchParams();
  const chosen = CATEGORY_ORDER.find((category) => category === params.get('category'));

  const term = query.trim().toLowerCase();
  const matches = (data?.tools ?? []).filter(
    (tool) =>
      (!chosen || tool.category === chosen) &&
      `${tool.name[language]} ${tool.description[language]}`.toLowerCase().includes(term),
  );

  return (
    <div className="pt-6 sm:pt-12">
      <div className="sm:flex sm:items-center sm:gap-8">
        <SceneBanner />
        <div className="sm:flex-1">
          <h1 className="text-3xl font-extrabold tracking-tight sm:text-4xl">{t.tools.title}</h1>
          <p className="mt-3 max-w-xl leading-relaxed text-muted">{t.tools.intro}</p>

          <div className="relative mt-8 max-w-md">
            <label htmlFor="cari-tool" className="sr-only">
              {t.tools.search}
            </label>
            <Search
              size={18}
              aria-hidden
              className="pointer-events-none absolute top-1/2 left-4 -translate-y-1/2 text-muted"
            />
            <input
              id="cari-tool"
              type="search"
              value={query}
              onChange={(event) => setQuery(event.target.value)}
              placeholder={t.tools.searchHint}
              className="h-12 w-full rounded-xl border border-line bg-surface pr-4 pl-11 placeholder:text-muted"
            />
          </div>
        </div>
      </div>

      <div role="group" aria-label={t.tools.filter} className="mt-4 flex flex-wrap gap-2">
        {[undefined, ...CATEGORY_ORDER].map((category) => (
          <button
            key={category ?? 'all'}
            type="button"
            aria-pressed={category === chosen}
            onClick={() => setParams(category ? { category } : {}, { replace: true })}
            className={`min-h-11 cursor-pointer rounded-full border px-4 text-sm font-semibold transition-colors ${
              category === chosen
                ? 'border-brand bg-brand text-on-brand'
                : 'border-line bg-glass hover:border-brand hover:text-brand'
            }`}
          >
            {category ? t.tools.categories[category] : t.tools.everything}
          </button>
        ))}
      </div>

      {isPending && (
        <div role="status" className="mt-10">
          <span className="sr-only">{t.tools.loadingList}</span>
          <div className="grid gap-4 motion-safe:animate-pulse sm:grid-cols-2 lg:grid-cols-3">
            {Array.from({ length: 6 }, (_, index) => (
              <div key={index} className="h-32 rounded-2xl bg-line/60" />
            ))}
          </div>
        </div>
      )}

      {error && (
        <LoadError
          message={errorMessage(error)(t)}
          retrying={isFetching}
          onRetry={() => void refetch()}
        />
      )}

      {data && matches.length === 0 && (
        <p role="status" className="mt-10 text-muted">
          {t.tools.noMatch(query.trim())}
        </p>
      )}

      {/* Kunci baru memutar ulang animasi saat kategori diganti. */}
      <div key={chosen ?? 'all'} className="page-enter">
        {CATEGORY_ORDER.map((category) => {
          const tools = matches.filter((tool) => tool.category === category);
          if (tools.length === 0) return null;
          return (
            <section key={category} aria-labelledby={`kategori-${category}`} className="mt-10">
              <h2 id={`kategori-${category}`} className="text-lg font-bold">
                {t.tools.categories[category]}
              </h2>
              <ul className="mt-4 grid gap-4 sm:grid-cols-2 lg:grid-cols-3">
                {tools.map((tool) => (
                  <ToolCard key={tool.id} tool={tool} />
                ))}
              </ul>
            </section>
          );
        })}
      </div>
    </div>
  );
}
