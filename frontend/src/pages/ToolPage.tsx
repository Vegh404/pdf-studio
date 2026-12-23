import { Link, useParams } from 'react-router';
import { CATEGORIES } from '../features/tools/categories';
import { LoadError } from '../features/tools/LoadError';
import { ToolIcon } from '../features/tools/ToolIcon';
import { useTools } from '../features/tools/useTools';
import { UploadPanel } from '../features/upload/UploadPanel';
import { NotFoundPage } from './NotFoundPage';

export function ToolPage() {
  const { toolId } = useParams();
  const { data, error, isFetching, refetch } = useTools();

  if (error) {
    return (
      <LoadError message={error.message} retrying={isFetching} onRetry={() => void refetch()} />
    );
  }
  if (!data) {
    return (
      <p role="status" className="pt-12 text-muted">
        Memuat tool…
      </p>
    );
  }
  const tool = data.tools.find(({ id }) => id === toolId);
  if (!tool || tool.status === 'coming_soon') return <NotFoundPage />;

  const category = CATEGORIES[tool.category];
  return (
    <div className="mx-auto max-w-3xl pt-10">
      <Link to="/tools" className="text-sm font-semibold text-muted hover:text-ink">
        Semua tools
      </Link>
      <div className="mt-5 flex items-center gap-4">
        <span
          className={`grid size-12 shrink-0 place-items-center rounded-xl ${category.tint} ${category.text}`}
        >
          <ToolIcon id={tool.id} />
        </span>
        <h1 className="text-3xl font-extrabold tracking-tight sm:text-4xl">{tool.name}</h1>
      </div>
      <p className="mt-3 text-lg text-muted">{tool.description}</p>
      {tool.status === 'upload_only' && (
        <p className="mt-6 rounded-2xl bg-edit/12 px-5 py-4 leading-relaxed">
          <strong>Baru tahap unggah.</strong> File bisa diunggah dan diunduh kembali, tetapi belum
          bisa diproses. Penghapusan otomatis dari penyimpanan juga belum aktif, jadi jangan pakai
          dokumen penting.
        </p>
      )}
      <div className="mt-6">
        <UploadPanel key={tool.id} tool={tool} limits={data.limits} />
      </div>
    </div>
  );
}
