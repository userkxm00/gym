'use client';

import { useEffect, useState } from 'react';
import { ArrowUpIcon } from './icons';

export default function BackToTop() {
  const [show, setShow] = useState(false);

  useEffect(() => {
    const onScroll = () => setShow(window.scrollY > 600);
    onScroll();
    window.addEventListener('scroll', onScroll, { passive: true });
    return () => window.removeEventListener('scroll', onScroll);
  }, []);

  const toTop = () => {
    const reduced = window.matchMedia('(prefers-reduced-motion: reduce)').matches;
    window.scrollTo({ top: 0, behavior: reduced ? 'auto' : 'smooth' });
  };

  return (
    <button
      type="button"
      className={`back-top${show ? ' show' : ''}`}
      onClick={toTop}
      aria-label="Back to top"
    >
      <ArrowUpIcon size={22} />
    </button>
  );
}
