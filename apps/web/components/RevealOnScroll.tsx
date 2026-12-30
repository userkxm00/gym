'use client';

import { useEffect } from 'react';
import { usePathname } from 'next/navigation';

/**
 * Adds `in-view` to every `.reveal` grid as it approaches the viewport,
 * triggering the staggered entrance animation in globals.css.
 * Re-runs on each route change (the layout itself persists across pages).
 */
export default function RevealOnScroll() {
  const pathname = usePathname();

  useEffect(() => {
    const els = Array.from(document.querySelectorAll('.reveal'));
    if (els.length === 0) return;
    const show = (el: Element) => el.classList.add('in-view');

    if (typeof IntersectionObserver === 'undefined') {
      els.forEach(show);
      return;
    }
    const io = new IntersectionObserver(
      (entries) =>
        entries.forEach((e) => {
          if (e.isIntersecting) {
            show(e.target);
            io.unobserve(e.target);
          }
        }),
      { threshold: 0.1, rootMargin: '0px 0px -6% 0px' },
    );
    els.forEach((el) => io.observe(el));
    const fallback = window.setTimeout(() => els.forEach(show), 1800);
    return () => {
      io.disconnect();
      window.clearTimeout(fallback);
    };
  }, [pathname]);

  return null;
}
