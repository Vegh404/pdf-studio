import { useMutation, useQueryClient } from '@tanstack/react-query';
import { KeyRound, SlidersHorizontal } from 'lucide-react';
import { useState, type FormEvent } from 'react';
import { Card } from '../../components/Card';
import { errorMessage } from '../../lib/api';
import { useText } from '../../lib/i18n';
import { useAdminText } from '../../lib/i18n/admin';
import { changePassword, saveSettings, type Me, type Settings } from './api';
import { Field, Loaded, useAdminData } from './parts';

const BUTTON = 'button-main disabled:cursor-not-allowed disabled:opacity-50';

function LimitsForm({ settings, readOnly }: { settings: Settings; readOnly: boolean }) {
  const t = useText();
  const a = useAdminText();
  const client = useQueryClient();
  const [upload, setUpload] = useState(String(settings.max_upload_mb));
  const [retention, setRetention] = useState(String(settings.retention_minutes));
  const save = useMutation({
    mutationFn: () =>
      saveSettings({ max_upload_mb: Number(upload), retention_minutes: Number(retention) }),
    onSuccess: (saved) => client.setQueryData(['admin', '/settings'], saved),
  });
  const submit = (event: FormEvent) => {
    event.preventDefault();
    save.mutate();
  };
  return (
    <form onSubmit={submit} onChange={() => save.reset()} className="space-y-5">
      <Field
        label={a.limits.upload}
        hint={a.limits.uploadHint(settings.max_upload_mb_limit)}
        type="number"
        required
        min={1}
        max={settings.max_upload_mb_limit}
        value={upload}
        disabled={readOnly}
        onChange={(event) => setUpload(event.target.value)}
      />
      <Field
        label={a.limits.retention}
        hint={a.limits.retentionHint(
          settings.retention_minutes_min,
          settings.retention_minutes_max,
        )}
        type="number"
        required
        min={settings.retention_minutes_min}
        max={settings.retention_minutes_max}
        value={retention}
        disabled={readOnly}
        onChange={(event) => setRetention(event.target.value)}
      />
      {readOnly ? (
        <p className="text-muted">{a.limits.readOnly}</p>
      ) : (
        <button type="submit" disabled={save.isPending} className={BUTTON}>
          {save.isPending ? a.limits.saving : a.limits.save}
        </button>
      )}
      {save.isSuccess && (
        <p role="status" className="font-semibold text-organize">
          {a.limits.saved}
        </p>
      )}
      {save.error && (
        <p role="alert" className="font-semibold text-danger">
          {errorMessage(save.error)(t)}
        </p>
      )}
    </form>
  );
}

function PasswordForm({ username }: { username: string }) {
  const t = useText();
  const a = useAdminText();
  const [current, setCurrent] = useState('');
  const [next, setNext] = useState('');
  const [repeat, setRepeat] = useState('');
  const [mismatch, setMismatch] = useState(false);
  const save = useMutation({
    mutationFn: () => changePassword(current, next),
    onSuccess: () => {
      setCurrent('');
      setNext('');
      setRepeat('');
    },
  });
  const submit = (event: FormEvent) => {
    event.preventDefault();
    setMismatch(next !== repeat);
    if (next === repeat) save.mutate();
  };
  return (
    <form
      onSubmit={submit}
      onChange={() => {
        save.reset();
        setMismatch(false);
      }}
      className="space-y-5"
    >
      {/* Membantu pengelola password mengenali akunnya. */}
      <input type="text" autoComplete="username" value={username} readOnly hidden />
      <Field
        label={a.account.current}
        type="password"
        autoComplete="current-password"
        required
        value={current}
        onChange={(event) => setCurrent(event.target.value)}
      />
      <Field
        label={a.account.new}
        hint={a.account.hint}
        type="password"
        autoComplete="new-password"
        required
        minLength={12}
        maxLength={200}
        value={next}
        onChange={(event) => setNext(event.target.value)}
      />
      <Field
        label={a.account.repeat}
        type="password"
        autoComplete="new-password"
        required
        value={repeat}
        onChange={(event) => setRepeat(event.target.value)}
      />
      <button type="submit" disabled={save.isPending} className={BUTTON}>
        {save.isPending ? a.limits.saving : a.account.save}
      </button>
      {save.isSuccess && (
        <p role="status" className="font-semibold text-organize">
          {a.account.saved}
        </p>
      )}
      {(mismatch || save.error) && (
        <p role="alert" className="font-semibold text-danger">
          {mismatch ? a.account.mismatch : errorMessage(save.error)(t)}
        </p>
      )}
    </form>
  );
}

export function SettingsTab({ me }: { me: Me }) {
  const a = useAdminText();
  const query = useAdminData<Settings>('/settings');
  return (
    <div className="grid items-start gap-5 lg:grid-cols-2">
      <Card title={a.limits.title} icon={SlidersHorizontal}>
        <Loaded query={query}>
          {(settings) => <LimitsForm settings={settings} readOnly={me.role !== 'admin'} />}
        </Loaded>
      </Card>
      <Card title={a.account.title} icon={KeyRound}>
        <PasswordForm username={me.username} />
      </Card>
    </div>
  );
}
