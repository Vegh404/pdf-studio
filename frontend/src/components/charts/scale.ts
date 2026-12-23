/** Angka bulat untuk sumbu, dari nol sampai sedikit di atas nilai terbesar. */
export function ticks(max: number, wanted = 3): number[] {
  const rough = Math.max(1, max) / wanted;
  const power = 10 ** Math.floor(Math.log10(rough));
  const step = Math.max(1, [1, 2, 5, 10].map((unit) => unit * power).find((s) => s >= rough) ?? 1);
  const count = Math.ceil(Math.max(1, max) / step);
  return Array.from({ length: count + 1 }, (_, index) => index * step);
}
