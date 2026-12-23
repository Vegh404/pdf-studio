import { render, screen } from '@testing-library/react';
import { afterEach, expect, it, vi } from 'vitest';
import { ErrorBoundary } from './ErrorBoundary';

afterEach(() => vi.restoreAllMocks());

it('menjelaskan halaman yang gagal dimuat, bukan layar kosong', () => {
  vi.spyOn(console, 'error').mockImplementation(() => undefined);
  const Broken = () => {
    throw new Error('Failed to fetch dynamically imported module');
  };
  render(
    <ErrorBoundary>
      <Broken />
    </ErrorBoundary>,
  );
  expect(screen.getByRole('alert')).toHaveTextContent('Halaman ini gagal dimuat');
  expect(screen.getByRole('button', { name: 'Muat ulang' })).toBeInTheDocument();
});
