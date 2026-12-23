import { Search } from 'lucide-react';
import { useState } from 'react';
import { CATEGORIES, CATEGORY_ORDER } from '../features/tools/categories';
import { ToolCard } from '../features/tools/ToolCard';
import { useTools } from '../features/tools/useTools';

export function ToolsPage() {
  const { data, error, isPending, isFetching, refetch } = useTools();
  const [query, setQuery] = useState('');

  const term = query.trim().toLowerCase();
  const matches = (data?.tools ?? []).filter((tool) =>
    `${tool.name} ${tool.description}`.toLowerCase().includes(term),
  );

  return (
    <div className="pt-12">
      <h1 className="text-3xl font-extrabold tracking-tight sm:text-4xl">Tools</h1>
      <p className="mt-3 max-w-xl leading-relaxed text-muted">
        Tool bertanda “Segera hadir” masih dikerjakan dan belum dapat dipakai.
      </p>

      <div className="relative mt-8 max-w-md">
        <label htmlFor="cari-tool" className="sr-only">
          Cari tool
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
          placeholder="Cari, misalnya Word"
          className="h-12 w-full rounded-xl border border-line bg-surface pr-4 pl-11 placeholder:text-muted"
        />
      </div>

      {isPending && (
        <div role="status" className="mt-10">
          <span className="sr-only">Memuat daftar tool</span>
          <div className="grid gap-4 motion-safe:animate-pulse sm:grid-cols-2 lg:grid-cols-3">
            {Array.from({ length: 6 }, (_, index) => (
              <div key={index} className="h-32 rounded-2xl bg-line/60" />
            ))}
          </div>
        </div>
      )}

      {error && (
        <div role="alert" className="mt-10 rounded-2xl border border-line bg-surface p-6">
          <h2 className="font-bold">Daftar tool gagal dimuat</h2>
          <p className="mt-1 text-muted">{error.message}</p>
          <button
            type="button"
            onClick={() => void refetch()}
            disabled={isFetching}
            className="mt-4 min-h-11 cursor-pointer rounded-xl bg-brand px-5 font-bold text-on-brand disabled:cursor-default disabled:opacity-60"
          >
            {isFetching ? 'Memuat…' : 'Coba lagi'}
          </button>
        </div>
      )}

      {data && matches.length === 0 && (
        <p role="status" className="mt-10 text-muted">
          Tidak ada tool yang cocok dengan “{query.trim()}”.
        </p>
      )}

      {CATEGORY_ORDER.map((category) => {
        const tools = matches.filter((tool) => tool.category === category);
        if (tools.length === 0) return null;
        return (
          <section key={category} aria-labelledby={`kategori-${category}`} className="mt-10">
            <h2
              id={`kategori-${category}`}
              className={`text-lg font-bold ${CATEGORIES[category].text}`}
            >
              {CATEGORIES[category].label}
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
  );
}
