/**
 * ID job terakhir setiap tool, hanya untuk tab ini. Kuncinya sendiri ada di cookie HttpOnly.
 */
const key = (toolId: string) => `pdf-studio-job-${toolId}`;

export function remember(toolId: string, jobId: string | null) {
  try {
    if (jobId) sessionStorage.setItem(key(toolId), jobId);
    else sessionStorage.removeItem(key(toolId));
  } catch {
    // Tanpa penyimpanan, job tetap jalan tetapi tidak pulih setelah halaman dimuat ulang.
  }
}

export function recall(toolId: string): string | null {
  try {
    return sessionStorage.getItem(key(toolId));
  } catch {
    return null;
  }
}

/** Kode error untuk job yang tidak akan bisa dibuka lagi. */
export const ENDED = new Set(['JOB_EXPIRED', 'JOB_CANCELLED', 'NOT_FOUND']);
