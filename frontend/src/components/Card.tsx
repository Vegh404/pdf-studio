import type { LucideIcon } from 'lucide-react';
import { useId, type ReactNode } from 'react';

interface Props {
  title: string;
  icon: LucideIcon;
  /** Isi di sisi kanan judul. */
  aside?: ReactNode;
  className?: string;
  children: ReactNode;
}

export function Card({ title, icon: Icon, aside, className = '', children }: Props) {
  const id = useId();
  return (
    <section aria-labelledby={id} className={`glass min-w-0 rounded-3xl p-5 sm:p-6 ${className}`}>
      <div className="mb-4 flex flex-wrap items-center gap-x-3 gap-y-1">
        <Icon size={20} aria-hidden className="shrink-0 text-brand" />
        <h2 id={id} className="mr-auto text-lg font-bold">
          {title}
        </h2>
        {aside}
      </div>
      {children}
    </section>
  );
}
