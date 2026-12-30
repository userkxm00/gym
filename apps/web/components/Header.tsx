'use client';

import { useEffect, useState } from 'react';
import Link from 'next/link';
import { usePathname } from 'next/navigation';
import { useLang } from './LanguageProvider';
import { DumbbellIcon, GlobeIcon, MenuIcon, XIcon } from './icons';
import ThemeControls from './ThemeControls';

interface Props {
  gymName: string;
  logoUrl: string;
}

export default function Header({ gymName, logoUrl }: Props) {
  const { lang, setLang, t } = useLang();
  const pathname = usePathname();
  const [open, setOpen] = useState(false);
  const [scrolled, setScrolled] = useState(false);

  useEffect(() => {
    const onScroll = () => setScrolled(window.scrollY > 8);
    onScroll();
    window.addEventListener('scroll', onScroll, { passive: true });
    return () => window.removeEventListener('scroll', onScroll);
  }, []);

  const links = [
    { href: '/', label: t.navHome },
    { href: '/check', label: t.navCheck },
    { href: '/plans', label: t.navPlans },
    { href: '/trainers', label: t.navTrainers },
    { href: '/schedule', label: t.navSchedule },
    { href: '/announcements', label: t.navNews },
  ];

  const isActive = (href: string) => (href === '/' ? pathname === '/' : pathname?.startsWith(href));

  return (
    <header className={`site-header${scrolled ? ' scrolled' : ''}`}>
      <div className="container">
        <div className="header-inner">
          <Link href="/" className="brand" aria-label={gymName}>
            <span className="brand-mark">
              {logoUrl ? (
                // eslint-disable-next-line @next/next/no-img-element
                <img src={logoUrl} alt="" />
              ) : (
                <DumbbellIcon size={24} />
              )}
            </span>
            <span>{gymName}</span>
          </Link>

          <nav className="nav-links" aria-label="Main">
            {links.map((l) => (
              <Link key={l.href} href={l.href} className={isActive(l.href) ? 'active' : undefined}>
                {l.label}
              </Link>
            ))}
          </nav>

          <div className="lang-toggle" role="group" aria-label="Language">
            <GlobeIcon size={16} />
            <button type="button" className={lang === 'fr' ? 'active' : ''} onClick={() => setLang('fr')}>
              FR
            </button>
            <button type="button" className={lang === 'en' ? 'active' : ''} onClick={() => setLang('en')}>
              EN
            </button>
          </div>

          <ThemeControls />

          <button
            type="button"
            className="menu-btn"
            aria-label={open ? 'Close menu' : 'Open menu'}
            aria-expanded={open}
            onClick={() => setOpen((v) => !v)}
          >
            {open ? <XIcon size={22} /> : <MenuIcon size={22} />}
          </button>
        </div>

        <nav className={`mobile-nav${open ? ' open' : ''}`} aria-label="Mobile" onClick={() => setOpen(false)}>
          {links.map((l) => (
            <Link key={l.href} href={l.href} className={isActive(l.href) ? 'active' : undefined}>
              {l.label}
            </Link>
          ))}
        </nav>
      </div>
    </header>
  );
}
