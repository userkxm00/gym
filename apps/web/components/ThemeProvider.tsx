'use client';

import {
  createContext,
  useCallback,
  useContext,
  useEffect,
  useMemo,
  useState,
  type ReactNode,
} from 'react';

export type ThemeMode = 'dark' | 'light';

interface ThemeCtx {
  mode: ThemeMode;
  toggleMode: () => void;
  primaryOverride: string | null;
  setPrimaryOverride: (v: string | null) => void;
}

const Ctx = createContext<ThemeCtx>({
  mode: 'dark',
  toggleMode: () => {},
  primaryOverride: null,
  setPrimaryOverride: () => {},
});

export function useTheme(): ThemeCtx {
  return useContext(Ctx);
}

export default function ThemeProvider({ children }: { children: ReactNode }) {
  const [mode, setMode] = useState<ThemeMode>('dark');
  const [primaryOverride, setPrimaryOverrideState] = useState<string | null>(null);

  // Initial values: saved preference -> system preference -> dark.
  useEffect(() => {
    try {
      const savedMode = window.localStorage.getItem('gymflow-theme-mode');
      if (savedMode === 'light' || savedMode === 'dark') {
        setMode(savedMode);
      } else if (window.matchMedia('(prefers-color-scheme: light)').matches) {
        setMode('light');
      }
      const savedPrimary = window.localStorage.getItem('gymflow-primary');
      if (savedPrimary) setPrimaryOverrideState(savedPrimary);
    } catch {
      // storage unavailable — keep defaults
    }
  }, []);

  useEffect(() => {
    document.documentElement.dataset.theme = mode;
    try {
      window.localStorage.setItem('gymflow-theme-mode', mode);
    } catch {}
  }, [mode]);

  // The gym's own color is rendered server-side on <body>; a visitor's
  // personal pick overrides it on the same element, reset removes it.
  useEffect(() => {
    const b = document.body;
    if (primaryOverride) {
      b.style.setProperty('--primary', primaryOverride);
    } else {
      b.style.removeProperty('--primary');
    }
  }, [primaryOverride]);

  const toggleMode = useCallback(() => {
    setMode((m) => (m === 'dark' ? 'light' : 'dark'));
  }, []);

  const setPrimaryOverride = useCallback((v: string | null) => {
    setPrimaryOverrideState(v);
    try {
      if (v) window.localStorage.setItem('gymflow-primary', v);
      else window.localStorage.removeItem('gymflow-primary');
    } catch {}
  }, []);

  const value = useMemo<ThemeCtx>(
    () => ({ mode, toggleMode, primaryOverride, setPrimaryOverride }),
    [mode, toggleMode, primaryOverride, setPrimaryOverride],
  );

  return <Ctx.Provider value={value}>{children}</Ctx.Provider>;
}
