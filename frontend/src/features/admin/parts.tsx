import { keepPreviousData, useQuery } from '@tanstack/react-query';
import { ChevronLeft, ChevronRight } from 'lucide-react';
import { useId, type InputHTMLAttributes, type ReactNode } from 'react';
import { errorMessage } from '../../lib/api';
import { useLanguage, useText } from '../../lib/i18n';
import { useAdminText } from '../../lib/i18n/admin';
import { LoadError } from '../tools/LoadError';
import { useTools } from '../tools/useTools';
import { adminGet, type Page } from './api';

const FIELD = 'h-11 w-full rounded-xl border border-line bg-surface px-3 text-ink';

export const PERIODS = [7, 14, 30];

/** Data lama tetap tampil selama filter baru dimuat. */
export function useAdminData<T>(path: string, refetchInterval: number | false = false) {
  return useQuery({
    queryKey: ['admin', path],
    queryFn: ({ signal }) => adminGet<T>(path, signal),
    placeholderData: keepPreviousData,
    refetchInterval,
  });
}

/** Menampilkan keadaan memuat dan gagal, lalu isi setelah data tersedia. */
export function Loaded<T>({
  query,
  children,
}: {
  query: ReturnType<typeof useAdminData<T>>;
  children: (data: T) => ReactNode;
}) {
  const t = useText();
  const a = useAdminText();
  const { data, error, isFetching, isPlaceholderData, refetch } = query;
  if (data !== undefined && !(error && isPlaceholderData)) {
    return (
      <div className={isPlaceholderData ? 'opacity-60 transition-opacity' : ''}>
        {children(data)}
      </div>
    );
  }
  if (error) {
    return (
      <LoadError
        message={errorMessage(error)(t)}
        retrying={isFetching}
        onRetry={() => void refetch()}
      />
    );
  }
  return (
    <p role="status" className="glass rounded-3xl p-8 text-center text-muted">
      {a.loading}
    </p>
  );
}

export function useToolName() {
  const language = useLanguage();
  const tools = useTools().data?.tools;
  return (id: string) => tools?.find((tool) => tool.id === id)?.name[language] ?? id;
}

export function useDateTime() {
  const { locale } = useText();
  const formatter = new Intl.DateTimeFormat(locale, { dateStyle: 'medium', timeStyle: 'short' });
  return (value: string) => formatter.format(new Date(value));
}

export function PeriodPicker({
  value,
  onChange,
}: {
  value: number;
  onChange: (n: number) => void;
}) {
  const a = useAdminText();
  return (
    <div role="group" aria-label={a.period} className="flex flex-wrap gap-2">
      {PERIODS.map((days) => (
        <button
          key={days}
          type="button"
          aria-pressed={days === value}
          onClick={() => onChange(days)}
          className={`min-h-11 cursor-pointer rounded-full border px-4 text-sm font-semibold ${
            days === value
              ? 'border-brand bg-brand text-on-brand'
              : 'border-line bg-glass hover:border-brand'
          }`}
        >
          {a.days(days)}
        </button>
      ))}
    </div>
  );
}

export function Field({
  label,
  hint,
  ...input
}: { label: string; hint?: string } & InputHTMLAttributes<HTMLInputElement>) {
  const id = useId();
  return (
    <div>
      <label htmlFor={id} className="mb-1.5 block text-sm font-semibold">
        {label}
      </label>
      <input
        id={id}
        aria-describedby={hint ? `${id}-hint` : undefined}
        className={`${FIELD} disabled:opacity-60`}
        {...input}
      />
      {hint && (
        <p id={`${id}-hint`} className="mt-1.5 text-sm text-muted">
          {hint}
        </p>
      )}
    </div>
  );
}

export function Select({
  label,
  value,
  options,
  onChange,
}: {
  label: string;
  value: string;
  options: { value: string; label: string }[];
  onChange: (value: string) => void;
}) {
  const id = useId();
  const a = useAdminText();
  return (
    <div>
      <label htmlFor={id} className="mb-1.5 block text-sm font-semibold">
        {label}
      </label>
      <select
        id={id}
        value={value}
        onChange={(event) => onChange(event.target.value)}
        className={FIELD}
      >
        <option value="">{a.filters.any}</option>
        {options.map((option) => (
          <option key={option.value} value={option.value}>
            {option.label}
          </option>
        ))}
      </select>
    </div>
  );
}

/** Tabel yang bergeser sendiri di layar sempit, bukan menggeser halaman. */
export function Table({
  label,
  columns,
  rows,
}: {
  label: string;
  columns: string[];
  rows: { key: string | number; cells: ReactNode[] }[];
}) {
  return (
    <div
      role="region"
      aria-label={label}
      tabIndex={0}
      className="glass overflow-x-auto rounded-2xl"
    >
      <table className="w-full text-left text-sm">
        <thead>
          <tr className="border-b border-line text-muted">
            {columns.map((column) => (
              <th key={column} scope="col" className="px-4 py-3 font-semibold whitespace-nowrap">
                {column}
              </th>
            ))}
          </tr>
        </thead>
        <tbody className="divide-y divide-line">
          {rows.map(({ key, cells }) => (
            <tr key={key}>
              {cells.map((cell, index) => (
                <td key={columns[index]} className="px-4 py-3 whitespace-nowrap tabular-nums">
                  {cell}
                </td>
              ))}
            </tr>
          ))}
        </tbody>
      </table>
    </div>
  );
}

export function Empty({ children }: { children: ReactNode }) {
  return <p className="glass rounded-2xl p-8 text-center text-muted">{children}</p>;
}

export function Pager({
  page,
  data,
  onChange,
}: {
  page: number;
  data: Page<unknown>;
  onChange: (page: number) => void;
}) {
  const a = useAdminText();
  const { locale } = useText();
  const last = Math.max(1, Math.ceil(data.total / data.page_size));
  const number = (value: number) => value.toLocaleString(locale);
  const button =
    'grid size-11 cursor-pointer place-items-center rounded-full border border-line bg-glass disabled:cursor-not-allowed disabled:opacity-40';
  if (last === 1 && page === 1) return null;
  return (
    <div className="mt-4 flex items-center justify-end gap-3">
      <span aria-live="polite" className="text-sm">
        {a.page(number(page), number(last))}
      </span>
      <button
        type="button"
        aria-label={a.previous}
        disabled={page <= 1}
        onClick={() => onChange(page - 1)}
        className={button}
      >
        <ChevronLeft size={18} aria-hidden />
      </button>
      <button
        type="button"
        aria-label={a.next}
        disabled={page >= last}
        onClick={() => onChange(page + 1)}
        className={button}
      >
        <ChevronRight size={18} aria-hidden />
      </button>
    </div>
  );
}
