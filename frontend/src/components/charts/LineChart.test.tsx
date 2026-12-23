import { fireEvent, render, screen } from '@testing-library/react';
import { describe, expect, it } from 'vitest';
import { LineChart } from './LineChart';
import { ticks } from './scale';

describe('grafik garis', () => {
  it('memakai angka bulat yang selalu memuat nilai terbesar', () => {
    expect(ticks(0)).toEqual([0, 1]);
    expect(ticks(2)).toEqual([0, 1, 2]);
    expect(ticks(111)).toEqual([0, 50, 100, 150]);
    expect(ticks(9_500)).toEqual([0, 5000, 10_000]);
  });

  it('bisa dibaca lewat keyboard dan tabel', () => {
    const series = [
      { key: 'ok', label: 'Berhasil', color: '--chart-1', values: [3, 1200] },
      { key: 'gagal', label: 'Gagal', color: '--chart-2', values: [0, 4] },
    ];
    render(<LineChart title="Per hari" days={['2026-03-01', '2026-03-02']} series={series} />);
    expect(screen.getByRole('table', { name: 'Per hari' })).toHaveTextContent('1.200');

    const chart = screen.getByRole('group', { name: 'Per hari' });
    expect(screen.queryByRole('status')).not.toBeInTheDocument();
    fireEvent.keyDown(chart, { key: 'ArrowLeft' });
    expect(screen.getByRole('status')).toHaveTextContent(/Senin, 2 Maret.*1\.200Berhasil4Gagal/);
    fireEvent.keyDown(chart, { key: 'ArrowLeft' });
    fireEvent.keyDown(chart, { key: 'ArrowLeft' });
    expect(screen.getByRole('status')).toHaveTextContent(/Minggu, 1 Maret/);
  });
});
