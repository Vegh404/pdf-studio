import { useEffect, useState } from 'react';

interface Props {
  deadline: number;
  onExpire: () => void;
}

const pad = (value: number) => String(value).padStart(2, '0');

/** Hanya penunjuk waktu; server yang memutuskan kapan akses berakhir. */
export function Countdown({ deadline, onExpire }: Props) {
  const [now, setNow] = useState(() => Date.now());
  const seconds = Math.max(0, Math.ceil((deadline - now) / 1000));

  useEffect(() => {
    const timer = setInterval(() => {
      const current = Date.now();
      setNow(current);
      if (current >= deadline) {
        clearInterval(timer);
        onExpire();
      }
    }, 1000);
    return () => clearInterval(timer);
  }, [deadline, onExpire]);

  return (
    <span className="font-bold tabular-nums">
      {pad(Math.floor(seconds / 60))}:{pad(seconds % 60)}
    </span>
  );
}
