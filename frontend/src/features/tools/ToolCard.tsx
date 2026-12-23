import { Link } from 'react-router';
import type { Tool } from '../../lib/api';
import { CATEGORIES } from './categories';
import { ToolIcon } from './ToolIcon';

const STATUS_LABEL: Record<Tool['status'], string | null> = {
  available: null,
  upload_only: 'Coba unggah, proses segera hadir',
  coming_soon: 'Segera hadir',
};

export function ToolCard({ tool }: { tool: Tool }) {
  const category = CATEGORIES[tool.category];
  const label = STATUS_LABEL[tool.status];
  const open = tool.status !== 'coming_soon';
  return (
    <li
      className={`relative flex gap-4 rounded-2xl border border-line bg-surface p-5 shadow-card ${
        open ? 'transition-transform hover:-translate-y-0.5' : ''
      }`}
    >
      <span
        className={`grid size-11 shrink-0 place-items-center rounded-xl ${category.tint} ${category.text}`}
      >
        <ToolIcon id={tool.id} />
      </span>
      <div className="min-w-0">
        <h3 className="font-bold">
          {open ? (
            <Link to={`/tools/${tool.id}`} className="after:absolute after:inset-0">
              {tool.name}
            </Link>
          ) : (
            tool.name
          )}
        </h3>
        <p className="mt-1 text-sm leading-relaxed text-muted">{tool.description}</p>
        {label && <p className={`mt-3 text-xs font-bold ${category.text}`}>{label}</p>}
      </div>
    </li>
  );
}
