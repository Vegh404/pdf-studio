import { Send, X } from 'lucide-react';
import { useEffect, useRef, useState, type FormEvent } from 'react';
import { Link } from 'react-router';
import { askAssistant } from '../../lib/api';
import { useText } from '../../lib/i18n';
import { LAVI } from '../../lib/mascots';
import { useTools } from '../tools/useTools';
import {
  findTopic,
  isShort,
  linkTo,
  mentionedLinks,
  SUGGESTED,
  TOPIC_LINKS,
  type LinkId,
  type TopicId,
} from './topics';

/** Pertanyaan yang diketik disimpan apa adanya; selebihnya mengikuti bahasa yang dipakai. */
interface Exchange {
  typed: string | null;
  topic: TopicId | null;
  /** Jawaban AI. Jika gagal, jawaban siap pakai yang tampil. */
  ai?: 'pending' | { answer: string; links: LinkId[] };
}

const MEGABYTE = 1024 * 1024;
const MAX_QUESTION = 200;
const VISIBLE_SUGGESTIONS = 4;
/** Batas server untuk obrolan sebelumnya. */
const REMEMBERED = 2;
const MAX_REMEMBERED_ANSWER = 600;

function useFacts() {
  const { limits, assistant = false } = useTools().data ?? {};
  return {
    minutes: limits?.retention_minutes ?? 30,
    fileMb: limits ? Math.floor(limits.max_upload_bytes / MEGABYTE) : 50,
    files: limits?.max_files_per_job ?? 20,
    ai: assistant,
  };
}

function Face({ size }: { size: string }) {
  return (
    <img
      src={LAVI.avatar}
      alt=""
      width={256}
      height={256}
      className={`shrink-0 self-start rounded-full object-cover ${size}`}
    />
  );
}

function Panel({ history, facts, ask, close }: PanelProps) {
  const t = useText();
  const [question, setQuestion] = useState('');
  const panel = useRef<HTMLElement>(null);
  const latest = useRef<HTMLLIElement>(null);

  useEffect(() => {
    panel.current?.focus();
  }, []);

  useEffect(() => {
    // Pertanyaan terakhir diletakkan di atas supaya jawabannya terbaca dari awal.
    const item = latest.current;
    if (item?.parentElement) item.parentElement.scrollTop = item.offsetTop - 12;
  }, [history]);

  const waiting = history.at(-1)?.ai === 'pending';

  const submit = (event: FormEvent) => {
    event.preventDefault();
    const typed = question.trim();
    if (!typed || waiting) return;
    ask({ typed, topic: findTopic(typed) });
    setQuestion('');
  };

  const asked = history.map(({ topic }) => topic);
  const suggestions = SUGGESTED.filter((id) => !asked.includes(id)).slice(0, VISIBLE_SUGGESTIONS);

  return (
    <section
      ref={panel}
      tabIndex={-1}
      role="dialog"
      aria-label={t.chat.log}
      onKeyDown={(event) => event.key === 'Escape' && close()}
      className="fixed inset-x-2 bottom-2 z-30 flex h-[34rem] max-h-[calc(100dvh-5rem)] flex-col overflow-hidden rounded-3xl border border-line bg-surface shadow-card outline-none sm:left-auto sm:w-96 lg:right-6 lg:bottom-6"
    >
      <header className="flex items-center gap-3 border-b border-line bg-brand/10 px-4 py-2.5">
        <Face size="size-15" />
        <div className="leading-tight">
          <p className="font-extrabold">{t.chat.title}</p>
          <p className="text-xs text-muted">{t.chat.role}</p>
        </div>
        <button
          type="button"
          aria-label={t.chat.close}
          onClick={close}
          className="-mr-2 ml-auto grid size-11 cursor-pointer place-items-center rounded-full text-muted hover:text-ink"
        >
          <X size={20} aria-hidden />
        </button>
      </header>

      <ol
        role="log"
        aria-label={t.chat.log}
        className="relative flex-1 space-y-4 overflow-y-auto overscroll-contain p-4 text-[0.95rem] leading-relaxed"
      >
        <li>
          <img
            loading="lazy"
            src={LAVI.full}
            alt={t.chat.mascot}
            width={480}
            height={427}
            className="mx-auto h-auto w-40"
          />
          <p className="mt-2 rounded-2xl bg-brand/10 px-4 py-2.5">{t.chat.greeting}</p>
        </li>
        {history.map(({ typed, topic, ai }, index) => {
          const reply = topic && t.chat.topics[topic];
          const links = typeof ai === 'object' ? ai.links : ((topic && TOPIC_LINKS[topic]) ?? []);
          return (
            <li key={index} ref={index === history.length - 1 ? latest : undefined}>
              <p className="ml-auto w-fit max-w-[85%] rounded-2xl rounded-br-md bg-brand px-4 py-2 break-words text-on-brand">
                <span className="sr-only">{t.chat.you} </span>
                {typed ?? reply?.question}
              </p>
              <div className="mt-3 flex items-start gap-2">
                <Face size="size-12" />
                <div className="min-w-0 rounded-2xl rounded-tl-md bg-brand/10 px-4 py-2.5">
                  <p className="break-words">
                    {ai === 'pending' ? (
                      <span className="text-muted motion-safe:animate-pulse">
                        {t.chat.thinking}
                      </span>
                    ) : (
                      (ai?.answer ?? reply?.answer(facts) ?? t.chat.unknown)
                    )}
                  </p>
                  {ai !== 'pending' && links.length > 0 && (
                    <p className="mt-2 flex flex-wrap gap-2 pb-1">
                      {links.map((id) => (
                        <Link
                          key={id}
                          to={linkTo(id)}
                          onClick={() => {
                            // Di layar sempit obrolan menutupi halaman yang baru dibuka.
                            if (!window.matchMedia('(min-width: 64rem)').matches) close();
                          }}
                          className="rounded-full border border-brand bg-surface px-3 py-1.5 text-sm font-bold text-brand hover:bg-brand hover:text-on-brand"
                        >
                          {t.chat.links[id]}
                        </Link>
                      ))}
                    </p>
                  )}
                </div>
              </div>
            </li>
          );
        })}
        {!waiting && suggestions.length > 0 && (
          <li className="flex flex-wrap gap-2">
            {suggestions.map((topic) => (
              <button
                key={topic}
                type="button"
                onClick={() => ask({ typed: null, topic })}
                className="min-h-9 cursor-pointer rounded-full border border-line px-3 py-1.5 text-left text-sm font-semibold hover:border-brand hover:text-brand"
              >
                {t.chat.topics[topic].question}
              </button>
            ))}
          </li>
        )}
      </ol>

      <form onSubmit={submit} className="border-t border-line p-3">
        <div className="flex gap-2">
          <input
            value={question}
            onChange={(event) => setQuestion(event.target.value)}
            maxLength={MAX_QUESTION}
            aria-label={t.chat.placeholder}
            placeholder={t.chat.placeholder}
            enterKeyHint="send"
            autoComplete="off"
            className="min-h-11 min-w-0 flex-1 rounded-full border border-line bg-canvas px-4 text-base"
          />
          <button
            type="submit"
            aria-label={t.chat.send}
            disabled={waiting}
            className="grid size-11 shrink-0 cursor-pointer place-items-center rounded-full bg-brand text-on-brand disabled:cursor-default disabled:opacity-50"
          >
            <Send size={18} aria-hidden />
          </button>
        </div>
        <p className="mt-2 text-center text-xs text-muted">
          {facts.ai ? t.chat.aiNote : t.chat.note}
        </p>
      </form>
    </section>
  );
}

interface PanelProps {
  history: Exchange[];
  facts: ReturnType<typeof useFacts>;
  ask: (exchange: Exchange) => void;
  close: () => void;
}

/** Tombol Lavi di pojok kanan bawah. Obrolan hanya ada di memori halaman ini. */
export function Chat() {
  const t = useText();
  const facts = useFacts();
  const [open, setOpen] = useState(false);
  const [history, setHistory] = useState<Exchange[]>([]);
  const launcher = useRef<HTMLButtonElement>(null);
  const wasOpen = useRef(false);

  useEffect(() => {
    if (wasOpen.current && !open) launcher.current?.focus({ preventScroll: true });
    wasOpen.current = open;
  }, [open]);

  const ask = async (exchange: Exchange) => {
    const { typed, topic } = exchange;
    if (!facts.ai || !typed || (topic && isShort(typed))) {
      setHistory((list) => [...list, exchange]);
      return;
    }
    const earlier = history.slice(-REMEMBERED).map((past) => {
      const prepared = past.topic && t.chat.topics[past.topic];
      const answer =
        typeof past.ai === 'object' ? past.ai.answer : (prepared?.answer(facts) ?? t.chat.unknown);
      return {
        question: past.typed ?? prepared?.question ?? '',
        answer: answer.slice(0, MAX_REMEMBERED_ANSWER),
      };
    });
    // Pertanyaan berikutnya baru bisa dikirim setelah ini terjawab, jadi selalu yang terakhir.
    const finish = (ai: Exchange['ai']) =>
      setHistory((list) => [...list.slice(0, -1), { ...exchange, ai }]);
    setHistory((list) => [...list, { ...exchange, ai: 'pending' }]);
    try {
      const { answer } = await askAssistant(typed, earlier);
      finish({ answer, links: mentionedLinks(answer, t.chat.links) });
    } catch {
      finish(undefined);
    }
  };

  if (open) {
    return (
      <Panel
        history={history}
        facts={facts}
        ask={(exchange) => void ask(exchange)}
        close={() => setOpen(false)}
      />
    );
  }
  return (
    <button
      ref={launcher}
      type="button"
      aria-label={t.chat.open}
      title={t.chat.open}
      onClick={() => setOpen(true)}
      className="fixed right-3 bottom-3 z-10 cursor-pointer rounded-full transition-transform hover:-translate-y-1 lg:right-5 lg:bottom-4 lg:rounded-3xl"
    >
      <span className="block size-15 overflow-hidden rounded-full border-2 border-brand bg-surface shadow-card lg:hidden">
        <img
          loading="lazy"
          src={LAVI.face}
          alt=""
          width={192}
          height={192}
          className="h-auto w-full"
        />
      </span>
      <img
        loading="lazy"
        src={LAVI.full}
        alt=""
        width={480}
        height={427}
        className="h-auto w-32 drop-shadow-lg max-lg:hidden"
      />
    </button>
  );
}
