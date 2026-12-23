import { useMutation } from '@tanstack/react-query';
import { useState, type FormEvent } from 'react';
import { errorMessage } from '../../lib/api';
import { useText } from '../../lib/i18n';
import { useAdminText } from '../../lib/i18n/admin';
import { login } from './api';
import { Field } from './parts';

export function LoginForm({ onDone }: { onDone: () => void }) {
  const t = useText();
  const a = useAdminText();
  const [username, setUsername] = useState('');
  const [password, setPassword] = useState('');
  const attempt = useMutation({
    mutationFn: () => login(username.trim(), password),
    onSuccess: onDone,
    onError: () => setPassword(''),
  });
  const submit = (event: FormEvent) => {
    event.preventDefault();
    attempt.mutate();
  };
  return (
    <form
      onSubmit={submit}
      className="glass mx-auto mt-[10vh] max-w-md space-y-5 rounded-3xl p-6 sm:p-8"
    >
      <img src="/icon.svg" alt="" className="size-14" />
      <h1 className="text-2xl font-extrabold tracking-tight">{a.login.title}</h1>
      <Field
        label={a.login.username}
        autoComplete="username"
        autoCapitalize="none"
        spellCheck={false}
        required
        value={username}
        onChange={(event) => setUsername(event.target.value)}
      />
      <Field
        label={a.login.password}
        type="password"
        autoComplete="current-password"
        required
        value={password}
        onChange={(event) => setPassword(event.target.value)}
      />
      {attempt.error && (
        <p role="alert" className="font-semibold text-danger">
          {errorMessage(attempt.error)(t)}
        </p>
      )}
      <button
        type="submit"
        disabled={attempt.isPending}
        className="button-main w-full disabled:cursor-wait disabled:opacity-60"
      >
        {attempt.isPending ? a.login.working : a.login.submit}
      </button>
    </form>
  );
}
