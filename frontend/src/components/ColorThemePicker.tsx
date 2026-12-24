import { Check, ChevronDown, X } from 'lucide-react';
import { useEffect, useRef, useState } from 'react';
import { useText } from '../lib/i18n';
import { COLOR_THEMES, useColorTheme } from '../lib/theme';

function Swatch({ color }: { color: string }) {
  return (
    <span
      aria-hidden
      className="size-5 shrink-0 rounded-full border-3 border-white/60 bg-clip-padding ring-1 ring-ink/20"
      style={{ backgroundColor: color }}
    />
  );
}

export function ColorThemePicker() {
  const t = useText().layout.color;
  const { current, choose, reset } = useColorTheme();
  const [open, setOpen] = useState(false);
  const area = useRef<HTMLDivElement>(null);
  const button = useRef<HTMLButtonElement>(null);

  useEffect(() => {
    if (!open) return;
    const outside = (event: PointerEvent) => {
      if (!area.current?.contains(event.target as Node)) setOpen(false);
    };
    // Dipasang di dokumen karena Safari tidak memberi fokus ke tombol yang diklik.
    const escape = (event: KeyboardEvent) => {
      if (event.key !== 'Escape') return;
      setOpen(false);
      button.current?.focus();
    };
    document.addEventListener('pointerdown', outside);
    document.addEventListener('keydown', escape);
    return () => {
      document.removeEventListener('pointerdown', outside);
      document.removeEventListener('keydown', escape);
    };
  }, [open]);

  const close = () => {
    setOpen(false);
    button.current?.focus();
  };

  return (
    <div ref={area}>
      <button
        ref={button}
        type="button"
        aria-label={t.title}
        aria-expanded={open}
        aria-controls="tema-warna"
        onClick={() => setOpen(!open)}
        className="flex h-[46px] min-w-11 cursor-pointer items-center justify-center gap-2 rounded-full border border-line bg-glass text-sm font-bold sm:px-3.5"
      >
        <Swatch color={current.swatch} />
        <span className="max-sm:hidden xl:max-[1439px]:hidden">{t.button}</span>
        <ChevronDown
          size={16}
          aria-hidden
          className={`transition-transform max-sm:hidden ${open ? 'rotate-180' : ''}`}
        />
      </button>
      {open && (
        <div
          id="tema-warna"
          className="absolute top-full right-3 mt-2 max-h-[calc(100dvh-5rem)] w-80 max-w-[calc(100vw-1.5rem)] overflow-y-auto rounded-2xl border border-line bg-surface p-4 shadow-card sm:right-6"
        >
          <div className="flex items-start justify-between gap-2">
            <div>
              <p className="font-extrabold">{t.title}</p>
              <p className="text-xs text-muted">{t.intro}</p>
            </div>
            <button
              type="button"
              aria-label={t.close}
              onClick={close}
              className="-mt-1.5 -mr-1.5 grid size-10 shrink-0 cursor-pointer place-items-center rounded-full text-muted hover:text-ink"
            >
              <X size={18} aria-hidden />
            </button>
          </div>
          <fieldset className="mt-2 grid gap-1">
            <legend className="sr-only">{t.title}</legend>
            {COLOR_THEMES.map((theme) => (
              <label
                key={theme.id}
                className="flex min-h-11 cursor-pointer items-center gap-3 rounded-xl border border-transparent px-3 font-medium hover:bg-brand/8 has-checked:border-brand has-checked:bg-brand/10 has-focus-visible:outline-3 has-focus-visible:outline-brand"
              >
                <input
                  type="radio"
                  name="tema-warna"
                  className="sr-only"
                  checked={theme === current}
                  onChange={() => choose(theme)}
                />
                <Swatch color={theme.swatch} />
                {theme.name}
                {theme === current && (
                  <Check size={18} aria-hidden className="ml-auto text-brand" />
                )}
              </label>
            ))}
          </fieldset>
          <div className="mt-3 flex items-center justify-between gap-2 border-t border-line pt-2">
            <p className="text-xs text-muted">{t.saved}</p>
            <button
              type="button"
              onClick={reset}
              className="min-h-10 cursor-pointer px-2 text-sm font-bold text-brand hover:underline"
            >
              {t.reset}
            </button>
          </div>
        </div>
      )}
    </div>
  );
}
