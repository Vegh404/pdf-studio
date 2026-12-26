import { QueryClient, QueryClientProvider } from '@tanstack/react-query';
import { act, renderHook } from '@testing-library/react';
import { createElement, type ReactNode } from 'react';
import { expect, it } from 'vitest';
import type { ProcessOptions } from '../../lib/api';
import { useEditor } from './useEditor';

it('baru dianggap tersimpan setelah server selesai membuat PDF', async () => {
  const client = new QueryClient();
  const wrapper = ({ children }: { children: ReactNode }) =>
    createElement(QueryClientProvider, { client }, children);
  const sizes = [{ width: 100, height: 100 }];
  const { result, rerender } = renderHook(
    ({ completed }) => useEditor('edit', sizes, 'job-1', completed),
    {
      wrapper,
      initialProps: { completed: null as ProcessOptions | null },
    },
  );
  const leaving = () => {
    const event = new Event('beforeunload', { cancelable: true });
    window.dispatchEvent(event);
    return event.defaultPrevented;
  };
  expect(leaving()).toBe(false);

  const change = () =>
    act(() => result.current.change((draft) => ({ ...draft, sheets: [...draft.sheets] })));
  change();
  let sent: ProcessOptions | null = null;
  await act(async () => {
    sent = await result.current.save();
  });
  // Terkirim, tetapi belum ada hasilnya.
  expect(result.current.unsaved).toBe(true);
  expect(leaving()).toBe(true);

  rerender({ completed: sent });
  expect(result.current.unsaved).toBe(false);
  expect(leaving()).toBe(false);

  change();
  expect(result.current.unsaved).toBe(true);
});
