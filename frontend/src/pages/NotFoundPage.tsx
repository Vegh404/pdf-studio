import { Link } from 'react-router';

export function NotFoundPage() {
  return (
    <div className="pt-20">
      <h1 className="text-3xl font-extrabold tracking-tight">Halaman tidak ditemukan</h1>
      <p className="mt-3 text-muted">Alamatnya mungkin salah ketik atau sudah berubah.</p>
      <Link to="/" className="mt-6 inline-block font-bold text-brand underline underline-offset-4">
        Kembali ke beranda
      </Link>
    </div>
  );
}
