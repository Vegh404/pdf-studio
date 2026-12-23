import { motion } from 'framer-motion';
import { ArrowRight } from 'lucide-react';
import { Link } from 'react-router';

const GROUPS = [
  {
    title: 'Atur halaman',
    body: 'Gabungkan beberapa PDF, pisahkan rentang, atau ambil halaman tertentu.',
    color: 'text-organize',
  },
  {
    title: 'Konversi',
    body: 'Word, Excel, PowerPoint, dan gambar ke PDF, serta arah sebaliknya.',
    color: 'text-convert',
  },
  {
    title: 'Optimasi',
    body: 'Perkecil ukuran file dan bandingkan hasilnya sebelum mengunduh.',
    color: 'text-optimize',
  },
  {
    title: 'Edit dan OCR',
    body: 'Tambahkan teks, sorotan, dan tanda tangan, atau kenali teks hasil scan.',
    color: 'text-edit',
  },
];

const SHEETS = [
  { rotate: -11, x: -58, color: 'bg-convert' },
  { rotate: 9, x: 62, color: 'bg-edit' },
  { rotate: -2, x: 0, color: 'bg-organize' },
];

/** Ilustrasi lembar dokumen. Murni dekoratif. */
function PaperStack() {
  return (
    <div aria-hidden className="relative mx-auto h-72 w-full max-w-sm sm:h-80">
      {SHEETS.map(({ rotate, x, color }, index) => (
        <motion.div
          key={color}
          initial={{ y: 32, rotate: 0, x: 0 }}
          animate={{ y: 0, rotate, x }}
          transition={{ type: 'spring', stiffness: 90, damping: 16, delay: index * 0.08 }}
          className="absolute inset-x-0 top-4 mx-auto h-60 w-44 rounded-2xl border border-line bg-surface p-5 shadow-card sm:h-68 sm:w-50"
        >
          <div className={`h-16 rounded-lg ${color}`} />
          <div className="mt-5 h-2.5 w-4/5 rounded-full bg-ink/25" />
          <div className="mt-3 h-2 rounded-full bg-line" />
          <div className="mt-2.5 h-2 rounded-full bg-line" />
          <div className="mt-2.5 h-2 w-3/5 rounded-full bg-line" />
        </motion.div>
      ))}
    </div>
  );
}

export function HomePage() {
  return (
    <>
      <section className="grid items-center gap-10 py-14 md:grid-cols-[1.2fr_1fr] md:py-24">
        <div>
          <h1 className="text-4xl leading-[1.1] font-extrabold tracking-tight text-balance sm:text-5xl lg:text-6xl">
            Semua urusan PDF, beres di satu studio.
          </h1>
          <p className="mt-6 max-w-xl text-lg leading-relaxed text-muted">
            Gabung, pisah, konversi, dan edit dokumen langsung dari browser, tanpa membuat akun.
            Kami sedang menyiapkan setiap tool dan membukanya satu per satu.
          </p>
          <Link
            to="/tools"
            className="mt-8 inline-flex min-h-12 items-center gap-2 rounded-xl bg-brand px-6 font-bold text-on-brand transition-transform hover:-translate-y-0.5"
          >
            Lihat daftar tool <ArrowRight size={18} aria-hidden />
          </Link>
        </div>
        <PaperStack />
      </section>

      <section aria-labelledby="kategori" className="border-t border-line pt-14">
        <h2 id="kategori" className="text-2xl font-extrabold tracking-tight sm:text-3xl">
          Yang akan bisa Anda kerjakan
        </h2>
        <ul className="mt-8 grid gap-x-10 gap-y-8 sm:grid-cols-2 lg:grid-cols-4">
          {GROUPS.map(({ title, body, color }) => (
            <li key={title}>
              <h3 className={`text-lg font-bold ${color}`}>{title}</h3>
              <p className="mt-2 leading-relaxed text-muted">{body}</p>
            </li>
          ))}
        </ul>
      </section>

      <section className="mt-16 rounded-3xl bg-brand p-8 text-on-brand sm:p-12">
        <h2 className="text-2xl font-extrabold tracking-tight sm:text-3xl">
          Dokumen Anda hanya singgah 30 menit
        </h2>
        <p className="mt-4 max-w-2xl leading-relaxed">
          Saat unggahan dibuka, setiap file dan hasilnya kedaluwarsa 30 menit setelah unggahan
          pertama. Waktu itu tidak bertambah walaupun file dibuka atau diunduh.
        </p>
        <Link to="/privasi" className="mt-6 inline-block font-bold underline underline-offset-4">
          Baca aturan privasi
        </Link>
      </section>
    </>
  );
}
