import { Component, type ReactNode } from 'react';
import { useText } from '../lib/i18n';

function Message() {
  const t = useText();
  return (
    <div role="alert" className="glass mx-auto mt-16 max-w-xl rounded-3xl p-8">
      <h1 className="text-2xl font-extrabold tracking-tight">{t.crash.title}</h1>
      <p className="mt-3 text-muted">{t.crash.body}</p>
      <button type="button" onClick={() => window.location.reload()} className="button-main mt-6">
        {t.crash.reload}
      </button>
    </div>
  );
}

/** Misalnya kode halaman gagal diunduh karena koneksi putus atau ada versi baru. */
export class ErrorBoundary extends Component<{ children: ReactNode }, { failed: boolean }> {
  override state = { failed: false };

  static getDerivedStateFromError() {
    return { failed: true };
  }

  override render() {
    return this.state.failed ? <Message /> : this.props.children;
  }
}
