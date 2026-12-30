import { useEffect, useRef, useState } from 'react';
import { useApp } from '../store';

interface AsyncState<T> { data: T | null; loading: boolean; error: string | null }

/** Tiny data-fetching hook: re-runs when deps or the global refreshKey change. */
export function useAsync<T>(fn: () => Promise<T>, deps: unknown[] = []): AsyncState<T> & { reload: () => void } {
  const { refreshKey } = useApp();
  const [state, setState] = useState<AsyncState<T>>({ data: null, loading: true, error: null });
  const [tick, setTick] = useState(0);
  const fnRef = useRef(fn);
  fnRef.current = fn;

  useEffect(() => {
    let alive = true;
    setState((s) => ({ ...s, loading: true }));
    fnRef.current()
      .then((data) => { if (alive) setState({ data, loading: false, error: null }); })
      .catch((e: Error) => { if (alive) setState({ data: null, loading: false, error: e.message }); });
    return () => { alive = false; };
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [...deps, refreshKey, tick]);

  return { ...state, reload: () => setTick((t) => t + 1) };
}
