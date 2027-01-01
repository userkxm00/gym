'use client';

import { useEffect, useState } from 'react';
import { useLang } from './LanguageProvider';
import { WhatsAppIcon } from './icons';

export default function WhatsAppFloat({ href }: { href: string }) {
  const { t } = useLang();
  const [show, setShow] = useState(false);

  useEffect(() => {
    const onScroll = () => setShow(window.scrollY > 320);
    onScroll();
    window.addEventListener('scroll', onScroll, { passive: true });
    return () => window.removeEventListener('scroll', onScroll);
  }, []);

  if (!href || href === '#') return null;

  return (
    <a
      className={`wa-float${show ? ' wa-float-visible' : ''}`}
      href={href}
      target="_blank"
      rel="noreferrer"
      aria-label={t.whatsappFloat}
    >
      <WhatsAppIcon size={27} />
    </a>
  );
}
