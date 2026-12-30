import { createContext, useCallback, useContext, useEffect, useMemo, useRef, useState } from 'react';
import type { ReactNode } from 'react';
import { api } from './lib/api';
import { applyTheme } from './lib/format';
import type { Bootstrap, Gym, Session } from './types';

export type RouteName =
  | 'dashboard' | 'members' | 'plans' | 'subscriptions' | 'payments'
  | 'checkin' | 'reports' | 'announcements' | 'settings';

export interface Toast {
  id: number;
  message: string;
  kind: 'success' | 'error' | 'info';
}

interface Ctx {
  gym: Gym | null;
  session: Session | null;
  boot: Bootstrap | null;
  ready: boolean;
  loading: boolean;
  toasts: Toast[];
  route: RouteName;
  openMemberId: string | null;
  go: (route: RouteName) => void;
  openMember: (id: string | null) => void;
  toast: (message: string, kind?: Toast['kind']) => void;
  dismissToast: (id: number) => void;
  setBoot: (b: Bootstrap) => void;
  setGym: (g: Gym) => void;
  reload: () => Promise<void>;
  refreshKey: number;
  bump: () => void;
  signOut: () => Promise<void>;
  setLoading: (v: boolean) => void;
}

const AppCtx = createContext<Ctx | null>(null);

export function AppProvider({ children }: { children: ReactNode }) {
  const [boot, setBootState] = useState<Bootstrap | null>(null);
  const [ready, setReady] = useState(false);
  const [loading, setLoading] = useState(false);
  const [toasts, setToasts] = useState<Toast[]>([]);
  const [route, setRoute] = useState<RouteName>('dashboard');
  const [openMemberId, setOpenMemberId] = useState<string | null>(null);
  const [refreshKey, setRefreshKey] = useState(0);
  const toastId = useRef(0);

  const toast = useCallback((message: string, kind: Toast['kind'] = 'success') => {
    const id = ++toastId.current;
    setToasts((t) => [...t, { id, message, kind }]);
    setTimeout(() => setToasts((t) => t.filter((x) => x.id !== id)), 4200);
  }, []);

  const dismissToast = useCallback((id: number) => setToasts((t) => t.filter((x) => x.id !== id)), []);

  const setBoot = useCallback((b: Bootstrap) => {
    setBootState(b);
    if (b.gym?.theme) applyTheme(b.gym.theme);
  }, []);

  const reload = useCallback(async () => {
    const b = await api.bootstrap();
    setBoot(b);
    setRefreshKey((k) => k + 1);
  }, [setBoot]);

  useEffect(() => {
    api.bootstrap()
      .then((b) => {
        setBoot(b);
        if (!b.gym?.theme || b.gym.theme.preset === undefined) applyTheme({ preset: 'emerald', accent: '#10b981', mode: 'dark', radius: 16, font: 'Cairo' });
      })
      .catch(() => toast('تعذّر فتح قاعدة البيانات المحلية', 'error'))
      .finally(() => setReady(true));
  }, [setBoot, toast]);

  const setGym = useCallback((g: Gym) => {
    setBootState((prev) => (prev ? { ...prev, gym: g } : prev));
    applyTheme(g.theme);
  }, []);

  const signOut = useCallback(async () => {
    await api.logout();
    const b = await api.bootstrap();
    setBootState(b);
    setRoute('dashboard');
  }, []);

  const value = useMemo<Ctx>(() => ({
    gym: boot?.gym ?? null,
    session: boot?.session ?? null,
    boot,
    ready,
    loading,
    toasts,
    route,
    openMemberId,
    go: (r) => setRoute(r),
    openMember: (id) => { setOpenMemberId(id); if (id) setRoute('members'); },
    toast,
    dismissToast,
    setBoot,
    setGym,
    reload,
    refreshKey,
    bump: () => setRefreshKey((k) => k + 1),
    signOut,
    setLoading,
  }), [boot, ready, loading, toasts, route, openMemberId, toast, dismissToast, setBoot, setGym, reload, refreshKey, signOut]);

  return <AppCtx.Provider value={value}>{children}</AppCtx.Provider>;
}

export function useApp(): Ctx {
  const ctx = useContext(AppCtx);
  if (!ctx) throw new Error('useApp must be used inside <AppProvider>');
  return ctx;
}
