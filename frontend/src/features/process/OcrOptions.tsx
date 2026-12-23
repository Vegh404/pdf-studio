import { useState } from 'react';
import type { Limits } from '../../lib/api';
import { useLanguage, useText, type Language } from '../../lib/i18n';
import { useTools } from '../tools/useTools';
import { Notes } from './Notes';
import type { OptionsProps } from './ProcessPanel';
import { RunButton } from './RunButton';

/** Batas server; setiap bahasa tambahan memperlambat pengenalan. */
const MAX_LANGUAGES = 3;
const OWN: Record<Language, string> = { id: 'ind', en: 'eng' };

function languageName(code: string, locale: string) {
  try {
    const name = new Intl.DisplayNames(locale, { type: 'language' }).of(code.replace(/_.*/, ''));
    return name && name !== code ? `${name[0]?.toLocaleUpperCase(locale)}${name.slice(1)}` : code;
  } catch {
    return code;
  }
}

export function OcrOptions({
  limits,
  disabled,
  onRun,
}: Pick<OptionsProps, 'disabled' | 'onRun'> & { limits: Limits }) {
  const t = useText();
  const interfaceLanguage = useLanguage();
  const { refetch, isFetching } = useTools();
  const available = limits.ocr_languages;
  const [picked, setPicked] = useState<string[] | null>(null);
  const own = OWN[interfaceLanguage];
  const suggested = available.includes(own) ? [own] : available.slice(0, 1);
  const languages = (picked ?? suggested).filter((code) => available.includes(code));

  if (available.length === 0) {
    return (
      <>
        <p role="alert" className="font-semibold text-organize">
          {t.ocr.unavailable}
        </p>
        <RunButton disabled={isFetching} onClick={() => void refetch()}>
          {t.tools.retry}
        </RunButton>
      </>
    );
  }

  const toggle = (code: string) =>
    setPicked(
      languages.includes(code) ? languages.filter((one) => one !== code) : [...languages, code],
    );

  return (
    <>
      <fieldset disabled={disabled}>
        <legend className="font-bold">{t.ocr.languages}</legend>
        <p className="mt-1 text-sm text-muted">{t.ocr.languagesHint}</p>
        <div className="mt-3 flex flex-wrap gap-3">
          {available.map((code) => {
            const checked = languages.includes(code);
            return (
              <label
                key={code}
                className={`flex min-h-12 cursor-pointer items-center gap-3 rounded-xl border-2 px-4 font-semibold has-focus-visible:outline-3 has-focus-visible:outline-offset-2 has-focus-visible:outline-brand ${
                  checked ? 'border-brand bg-brand/8' : 'border-line'
                }`}
              >
                <input
                  type="checkbox"
                  checked={checked}
                  disabled={!checked && languages.length >= MAX_LANGUAGES}
                  onChange={() => toggle(code)}
                  className="size-5 accent-brand outline-none"
                />
                {languageName(code, t.locale)}
              </label>
            );
          })}
        </div>
      </fieldset>
      <div className="mt-5">
        <Notes title={t.office.notesTitle} items={t.ocr.notes(limits.ocr_max_pages)} />
      </div>
      <RunButton
        disabled={disabled || languages.length === 0}
        onClick={() => onRun({ tool: 'ocr', languages })}
      >
        {t.ocr.run}
      </RunButton>
    </>
  );
}
