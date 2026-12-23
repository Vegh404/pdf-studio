import type { Tool } from '../../lib/api';
import { CATEGORIES } from './categories';
import { ToolIcon } from './ToolIcon';

/** Belum berupa tautan karena halaman tool dibuat bersama pemrosesnya. */
export function ToolCard({ tool }: { tool: Tool }) {
  const category = CATEGORIES[tool.category];
  return (
    <li className="flex gap-4 rounded-2xl border border-line bg-surface p-5 shadow-card">
      <span
        className={`grid size-11 shrink-0 place-items-center rounded-xl ${category.tint} ${category.text}`}
      >
        <ToolIcon id={tool.id} />
      </span>
      <div className="min-w-0">
        <h3 className="font-bold">{tool.name}</h3>
        <p className="mt-1 text-sm leading-relaxed text-muted">{tool.description}</p>
        {tool.status === 'coming_soon' && (
          <p className={`mt-3 text-xs font-bold ${category.text}`}>Segera hadir</p>
        )}
      </div>
    </li>
  );
}
