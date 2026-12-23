import { QueryCache, QueryClient, QueryClientProvider, useQuery } from '@tanstack/react-query';
import { ArrowLeft, LogOut } from 'lucide-react';
import { useState } from 'react';
import { Link, useParams } from 'react-router';
import { LanguageSwitch, ThemeSwitch } from '../components/Layout';
import { ActivityTab } from '../features/admin/ActivityTab';
import { ErrorsTab } from '../features/admin/ErrorsTab';
import { JobsTab } from '../features/admin/JobsTab';
import { LoginForm } from '../features/admin/LoginForm';
import { OverviewTab } from '../features/admin/OverviewTab';
import { SettingsTab } from '../features/admin/SettingsTab';
import { adminGet, logout, type Me } from '../features/admin/api';
import { LoadError } from '../features/tools/LoadError';
import { ApiError, errorMessage } from '../lib/api';
import { useText } from '../lib/i18n';
import { useAdminText } from '../lib/i18n/admin';

const ME = ['admin', 'me'];
const TABS = ['overview', 'jobs', 'errors', 'activity', 'settings'] as const;
const signedOut = (error: unknown) => error instanceof ApiError && error.code === 'NOT_SIGNED_IN';

/** Data admin punya penyimpanan sendiri di memori, terpisah dari halaman publik. */
function createClient() {
  const client: QueryClient = new QueryClient({
    defaultOptions: {
      queries: { retry: (count, error) => count < 1 && !signedOut(error), staleTime: 5_000 },
    },
    queryCache: new QueryCache({
      // Sesi yang habis di tengah jalan langsung menutup data yang sedang tampil.
      onError: (error, query) => {
        if (!signedOut(error) || query.queryKey[1] === 'me') return;
        client.setQueryData(ME, null);
        client.removeQueries({ predicate: ({ queryKey }) => queryKey[1] !== 'me' });
      },
    }),
  });
  return client;
}

function Dashboard() {
  const t = useText();
  const a = useAdminText();
  const { tab: requested } = useParams();
  const tab = TABS.find((name) => name === requested) ?? 'overview';
  const [leaving, setLeaving] = useState(false);
  const session = useQuery({
    queryKey: ME,
    queryFn: async ({ signal }) => {
      try {
        return await adminGet<Me>('/me', signal);
      } catch (error) {
        if (signedOut(error)) return null;
        throw error;
      }
    },
  });
  const me = session.data;

  const leave = async () => {
    setLeaving(true);
    try {
      await logout();
    } catch (error) {
      if (!signedOut(error)) {
        setLeaving(false);
        window.alert(errorMessage(error)(t));
        return;
      }
    }
    // Memuat ulang membuang semua data admin dari memori.
    window.location.replace('/admin');
  };

  return (
    <div className="mx-auto min-h-dvh max-w-7xl px-4 pb-16 sm:px-6">
      <meta name="robots" content="noindex" />
      <header className="flex flex-wrap items-center gap-3 py-4">
        <Link
          to="/"
          className="mr-auto inline-flex min-h-11 items-center gap-2 font-semibold hover:text-brand"
        >
          <ArrowLeft size={18} aria-hidden /> {a.back}
        </Link>
        <LanguageSwitch />
        <ThemeSwitch />
        {me && (
          <button
            type="button"
            disabled={leaving}
            onClick={() => void leave()}
            className="inline-flex min-h-11 cursor-pointer items-center gap-2 rounded-full border border-line bg-glass px-4 font-semibold disabled:opacity-60"
          >
            <LogOut size={17} aria-hidden /> {a.logout}
          </button>
        )}
      </header>
      <main>
        {session.isPending && (
          <p role="status" className="py-20 text-center">
            {a.loading}
          </p>
        )}
        {session.error && me === undefined && (
          <LoadError
            message={errorMessage(session.error)(t)}
            retrying={session.isFetching}
            onRetry={() => void session.refetch()}
          />
        )}
        {me === null && <LoginForm onDone={() => void session.refetch()} />}
        {me && (
          <>
            <h1 className="text-3xl font-extrabold tracking-tight">{a.title}</h1>
            <p className="mt-1 text-muted">{me.username}</p>
            <nav aria-label={a.tabsLabel} className="my-5 flex gap-1 overflow-x-auto pb-1">
              {TABS.map((name) => (
                <Link
                  key={name}
                  to={name === 'overview' ? '/admin' : `/admin/${name}`}
                  aria-current={name === tab ? 'page' : undefined}
                  className={`shrink-0 rounded-full px-4 py-2.5 font-semibold ${
                    name === tab ? 'bg-brand text-on-brand' : 'hover:bg-brand/10'
                  }`}
                >
                  {a.tabs[name]}
                </Link>
              ))}
            </nav>
            {tab === 'overview' && <OverviewTab />}
            {tab === 'jobs' && <JobsTab />}
            {tab === 'errors' && <ErrorsTab />}
            {tab === 'activity' && <ActivityTab />}
            {tab === 'settings' && <SettingsTab me={me} />}
          </>
        )}
      </main>
    </div>
  );
}

export default function AdminPage() {
  const [client] = useState(createClient);
  return (
    <QueryClientProvider client={client}>
      <Dashboard />
    </QueryClientProvider>
  );
}
