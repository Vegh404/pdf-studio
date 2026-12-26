import { useId, useState, type SubmitEvent } from 'react';
import { useText } from '../../lib/i18n';
import { Notes } from './Notes';
import type { OptionsProps } from './ProcessPanel';
import { RunButton } from './RunButton';

/** Batas yang sama dengan server. */
const MIN_CHARACTERS = 4;
const MAX_BYTES = 127;
const tooLong = (password: string) => new TextEncoder().encode(password).length > MAX_BYTES;

type Props = Pick<OptionsProps, 'disabled' | 'onRun'>;

interface FieldProps {
  label: string;
  value: string;
  visible: boolean;
  disabled: boolean;
  autoComplete: 'new-password' | 'off';
  error: string | null;
  onChange: (value: string) => void;
}

function PasswordField({ label, value, visible, error, onChange, ...input }: FieldProps) {
  const id = useId();
  return (
    <div className="mt-4">
      <label htmlFor={id} className="block font-semibold">
        {label}
      </label>
      <input
        id={id}
        type={visible ? 'text' : 'password'}
        value={value}
        onChange={(event) => onChange(event.target.value)}
        aria-invalid={error !== null}
        aria-describedby={error ? `${id}-error` : undefined}
        autoCapitalize="none"
        autoCorrect="off"
        spellCheck={false}
        className="mt-2 block min-h-12 w-full max-w-md rounded-xl border-2 border-line bg-surface px-4"
        {...input}
      />
      {error && (
        <p id={`${id}-error`} className="mt-1 text-sm text-danger">
          {error}
        </p>
      )}
    </div>
  );
}

function ShowPassword({
  visible,
  onChange,
}: {
  visible: boolean;
  onChange: (on: boolean) => void;
}) {
  const t = useText();
  return (
    <label className="mt-3 flex min-h-11 w-fit cursor-pointer items-center gap-3">
      <input
        type="checkbox"
        checked={visible}
        onChange={(event) => onChange(event.target.checked)}
        className="size-5 accent-brand"
      />
      {t.password.show}
    </label>
  );
}

export function LockOptions({ disabled, onRun }: Props) {
  const t = useText();
  const [password, setPassword] = useState('');
  const [repeated, setRepeated] = useState('');
  const [visible, setVisible] = useState(false);
  const invalid = tooLong(password)
    ? t.password.tooLong
    : [...password].length < MIN_CHARACTERS
      ? t.password.tooShort(MIN_CHARACTERS)
      : null;
  const matches = password === repeated;
  const submit = (event: SubmitEvent) => {
    event.preventDefault();
    if (!disabled && !invalid && matches) onRun({ tool: 'lock', password });
  };
  const field = { visible, disabled, autoComplete: 'new-password' } as const;
  return (
    <form onSubmit={submit}>
      <PasswordField
        label={t.password.new}
        value={password}
        error={password ? invalid : null}
        onChange={setPassword}
        {...field}
      />
      <PasswordField
        label={t.password.repeat}
        value={repeated}
        error={repeated && !matches ? t.password.mismatch : null}
        onChange={setRepeated}
        {...field}
      />
      <ShowPassword visible={visible} onChange={setVisible} />
      <Notes title={t.office.notesTitle} items={t.password.lockNotes} />
      <RunButton disabled={disabled || invalid !== null || !matches}>{t.password.lock}</RunButton>
    </form>
  );
}

/** Tanpa pratinjau, karena browser belum bisa membuka isinya. */
export function UnlockOptions({ disabled, onRun }: Props) {
  const t = useText();
  const [password, setPassword] = useState('');
  const [visible, setVisible] = useState(false);
  const invalid = tooLong(password) ? t.password.tooLong : null;
  const submit = (event: SubmitEvent) => {
    event.preventDefault();
    if (!disabled && password && !invalid) onRun({ tool: 'unlock', password });
  };
  return (
    <form onSubmit={submit}>
      <PasswordField
        label={t.password.current}
        value={password}
        visible={visible}
        disabled={disabled}
        autoComplete="off"
        error={invalid}
        onChange={setPassword}
      />
      <ShowPassword visible={visible} onChange={setVisible} />
      <Notes title={t.office.notesTitle} items={t.password.unlockNotes} />
      <RunButton disabled={disabled || !password || invalid !== null}>
        {t.password.unlock}
      </RunButton>
    </form>
  );
}
