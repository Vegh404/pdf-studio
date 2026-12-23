const RULES = [
  {
    title: 'Dihitung dari unggahan pertama',
    body: 'File asli, hasil, pratinjau, dan ZIP memakai batas waktu yang sama. Membuka atau mengunduh file tidak memperpanjangnya.',
  },
  {
    title: 'Akses ditutup tepat waktu',
    body: 'Begitu 30 menit lewat, file tidak bisa dibuka lagi. Proses terpisah lalu menghapusnya dari penyimpanan, biasanya dalam beberapa menit, dan mencoba lagi jika gagal.',
  },
  {
    title: 'Yang tersisa hanya catatan anonim',
    body: 'Nama file dan kunci akses ikut dihapus. Kami menyimpan jenis tool, jumlah, ukuran, dan waktu proses selama 30 hari untuk statistik.',
  },
  {
    title: 'Hanya pemegang akses yang bisa membuka',
    body: 'Setiap pekerjaan memiliki kunci acak. Admin melihat data operasional, bukan isi dokumen.',
  },
];

export function PrivacyPage() {
  return (
    <article className="max-w-2xl pt-12">
      <h1 className="text-3xl font-extrabold tracking-tight sm:text-4xl">
        Privasi dan masa simpan file
      </h1>
      <p className="mt-4 leading-relaxed text-muted">
        Semua file dan hasilnya dihapus otomatis setelah 30 menit. Begini cara kerjanya.
      </p>
      <dl className="mt-10 space-y-8">
        {RULES.map(({ title, body }) => (
          <div key={title}>
            <dt className="text-lg font-bold">{title}</dt>
            <dd className="mt-2 leading-relaxed text-muted">{body}</dd>
          </div>
        ))}
      </dl>
    </article>
  );
}
