import { useCallback, useReducer } from 'react';

interface History<T> {
  past: T[];
  present: T;
  future: T[];
  /** Perubahan beruntun dengan kunci yang sama, misalnya satu geseran, menjadi satu langkah. */
  key: string | null;
}

type Action<T> =
  { type: 'change'; update: (current: T) => T; key: string | null } | { type: 'undo' | 'redo' };

const MAX_STEPS = 200;

export function reduceHistory<T>(state: History<T>, action: Action<T>): History<T> {
  const { past, present, future, key } = state;
  if (action.type === 'change') {
    const next = action.update(present);
    if (next === present) return state;
    const merged = action.key !== null && action.key === key;
    return {
      past: merged ? past : [...past, present].slice(-MAX_STEPS),
      present: next,
      future: [],
      key: action.key,
    };
  }
  if (action.type === 'undo') {
    const previous = past.at(-1);
    if (previous === undefined) return state;
    return {
      past: past.slice(0, -1),
      present: previous,
      future: [present, ...future],
      key: null,
    };
  }
  const [next, ...rest] = future;
  if (next === undefined) return state;
  return { past: [...past, present], present: next, future: rest, key: null };
}

export function useHistory<T>(initial: T) {
  const [state, dispatch] = useReducer(reduceHistory<T>, {
    past: [],
    present: initial,
    future: [],
    key: null,
  });
  const change = useCallback(
    (update: (current: T) => T, key: string | null = null) =>
      dispatch({ type: 'change', update, key }),
    [],
  );
  const undo = useCallback(() => dispatch({ type: 'undo' }), []);
  const redo = useCallback(() => dispatch({ type: 'redo' }), []);
  return {
    present: state.present,
    canUndo: state.past.length > 0,
    canRedo: state.future.length > 0,
    change,
    undo,
    redo,
  };
}
