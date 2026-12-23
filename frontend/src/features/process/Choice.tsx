interface Props<T extends string> {
  legend: string;
  name: string;
  value: T;
  /** Urutan pilihan; teksnya diambil dari `texts`. */
  options: readonly T[];
  texts: Record<T, { title: string; detail: string }>;
  disabled: boolean;
  onChange: (value: T) => void;
}

export function Choice<T extends string>({
  legend,
  name,
  value,
  options,
  texts,
  disabled,
  onChange,
}: Props<T>) {
  return (
    <fieldset disabled={disabled}>
      <legend className="font-bold">{legend}</legend>
      <div className="mt-3 grid gap-3 sm:grid-cols-2">
        {options.map((option) => (
          <label
            key={option}
            className={`flex cursor-pointer gap-3 rounded-xl border-2 p-4 has-focus-visible:outline-3 has-focus-visible:outline-offset-2 has-focus-visible:outline-brand ${
              option === value ? 'border-brand bg-brand/8' : 'border-line'
            }`}
          >
            <input
              type="radio"
              name={name}
              value={option}
              checked={option === value}
              onChange={() => onChange(option)}
              className="mt-1 size-4 shrink-0 accent-brand outline-none"
            />
            <span>
              <span className="block font-semibold">{texts[option].title}</span>
              <span className="mt-0.5 block text-sm leading-relaxed text-muted">
                {texts[option].detail}
              </span>
            </span>
          </label>
        ))}
      </div>
    </fieldset>
  );
}
