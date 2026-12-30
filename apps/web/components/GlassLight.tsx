'use client';

import { useEffect } from 'react';

/**
 * Apple-style interactive specular lighting: as the pointer moves over a
 * glass surface, CSS vars --mx/--my follow it so the radial highlight in
 * globals.css tracks the cursor like light bending through liquid glass.
 * Delegated + rAF-throttled; skipped entirely on touch devices.
 */
export default function GlassLight() {
  useEffect(() => {
    if (window.matchMedia('(pointer: coarse)').matches) return;
    let raf = 0;
    const onMove = (e: PointerEvent) => {
      cancelAnimationFrame(raf);
      raf = requestAnimationFrame(() => {
        const target = e.target as HTMLElement | null;
        const el = target?.closest?.(
          '.card, .header-inner, .tabbar, .schedule-row',
        ) as HTMLElement | null;
        if (!el) return;
        const r = el.getBoundingClientRect();
        if (r.width === 0 || r.height === 0) return;
        el.style.setProperty('--mx', `${(((e.clientX - r.left) / r.width) * 100).toFixed(1)}%`);
        el.style.setProperty('--my', `${(((e.clientY - r.top) / r.height) * 100).toFixed(1)}%`);
      });
    };
    document.addEventListener('pointermove', onMove, { passive: true });
    return () => {
      document.removeEventListener('pointermove', onMove);
      cancelAnimationFrame(raf);
    };
  }, []);

  return null;
}
