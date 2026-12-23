import { ChevronDown } from 'lucide-react';
import bolt from '../assets/icons/bolt.svg';
import cloud from '../assets/icons/cloud.svg';
import heart from '../assets/icons/heart.svg';
import shield from '../assets/icons/shield.svg';
import { AutoDelete } from '../features/home/AutoDelete';
import { Hero } from '../features/home/Hero';
import { PopularTools } from '../features/home/PopularTools';
import { RecentDocuments } from '../features/home/RecentDocuments';
import { UsageStats } from '../features/home/UsageStats';
import { useRetention } from '../features/tools/useTools';
import { useText } from '../lib/i18n';

const FEATURE_ICONS = [bolt, shield, cloud, heart];

export function HomePage() {
  const t = useText();
  const minutes = useRetention();
  return (
    <>
      <Hero />
      <PopularTools />
      <div className="mt-5 grid gap-5 md:grid-cols-2 xl:grid-cols-[4fr_5fr_4.5fr]">
        <AutoDelete />
        <UsageStats />
        <div className="min-w-0 md:col-span-2 xl:col-span-1 [&>section]:h-full">
          <RecentDocuments />
        </div>
      </div>
      <ul className="mt-8 grid gap-x-8 gap-y-5 px-2 sm:grid-cols-2 xl:grid-cols-4">
        {t.home.features.map(({ title, body }, index) => (
          <li key={title} className="flex items-center gap-3.5">
            <img src={FEATURE_ICONS[index]} alt="" className="size-9 shrink-0" />
            <div>
              <p className="font-bold">{title}</p>
              <p className="text-sm">{body}</p>
            </div>
          </li>
        ))}
      </ul>
      <section
        aria-labelledby="tanya"
        className="glass mx-auto mt-10 max-w-4xl rounded-3xl p-5 sm:p-8"
      >
        <h2 id="tanya" className="text-2xl font-extrabold tracking-tight">
          {t.home.faqTitle}
        </h2>
        <div className="mt-3 divide-y divide-line">
          {t.home.faq(minutes).map(({ question, answer }) => (
            <details key={question} className="group">
              <summary className="flex min-h-14 cursor-pointer list-none items-center justify-between gap-4 py-3 font-bold [&::-webkit-details-marker]:hidden">
                {question}
                <ChevronDown
                  size={18}
                  aria-hidden
                  className="shrink-0 text-brand transition-transform group-open:rotate-180"
                />
              </summary>
              <p className="max-w-2xl pb-5 leading-relaxed text-muted">{answer}</p>
            </details>
          ))}
        </div>
      </section>
    </>
  );
}
