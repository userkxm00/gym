'use client';

import { useEffect, useRef, useState } from 'react';
import { useLang } from './LanguageProvider';
import { getSupabase, supabaseConfigured } from '@/lib/supabase';
import { computeOpen, fmtTime, timeInZone, type GymSettings } from '@/lib/data';
import { ClockIcon } from './icons';

interface Props {
  settings: GymSettings;
  initialOpen: boolean;
}

/**
 * Live open/closed pill. Subscribes to Supabase Realtime on gym_settings so
 * flipping the switch in the desktop app updates every visitor instantly.
 */
export default function StatusBadge({ settings, initialOpen }: Props) {
  const { t } = useLang();
  const [open, setOpen] = useState(initialOpen);
  const settingsRef = useRef(settings);
  settingsRef.current = settings;

  useEffect(() => {
    if (!supabaseConfigured()) return;
    const sb = getSupabase();
    if (!sb) return;

    const channel = sb
      .channel('gym-status-live')
      .on(
        'postgres_changes',
        { event: '*', schema: 'public', table: 'gym_settings' },
        (payload: { new: Record<string, unknown> }) => {
          const n = payload.new ?? {};
          const cur = settingsRef.current;
          const next: GymSettings = {
            ...cur,
            isOpen: n.is_open === true ? true : n.is_open === false ? false : cur.isOpen,
            openMode: n.open_mode === 'manual' ? 'manual' : n.open_mode === 'auto' ? 'auto' : cur.openMode,
            opensAt: typeof n.opens_at === 'string' ? n.opens_at : cur.opensAt,
            closesAt: typeof n.closes_at === 'string' ? n.closes_at : cur.closesAt,
          };
          setOpen(computeOpen(next, timeInZone(next.timezone)));
        },
      )
      .subscribe();

    // Refresh every minute so schedule-based flips appear without reload.
    const timer = setInterval(() => {
      const cur = settingsRef.current;
      setOpen(computeOpen(cur, timeInZone(cur.timezone)));
    }, 60_000);

    return () => {
      clearInterval(timer);
      void sb.removeChannel(channel);
    };
  }, []);

  return (
    <span className={`status-pill ${open ? 'is-open' : 'is-closed'}`} role="status">
      <span className="dot" />
      {open ? t.open : t.closed}
      <span className="hours" style={{ display: 'inline-flex', alignItems: 'center', gap: 6 }}>
        <ClockIcon size={15} />
        {fmtTime(settings.opensAt)} — {fmtTime(settings.closesAt)}
      </span>
    </span>
  );
}
