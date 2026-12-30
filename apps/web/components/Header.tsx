'use client';

import { useEffect, useState } from 'react';
import Link from 'next/link';
import { usePathname } from 'next/navigation';
import { useLang } from './LanguageProvider';
import {
  CalendarIcon,
  ClockIcon,
  DumbbellIcon,
  GlobeIcon,
  HomeIcon,
  MegaphoneIcon,
  SearchIcon,
  UsersIcon,
} from './icons';
import ThemeControls from './ThemeControls';

interface Props {
  gymName: string;
  logoUrl: string;
}

export default function Header({ gymName, logoUrl }: Props) {
  const { lang, setLang, t } = useLang();
  const pathname = usePathname();
  const [scrolled, setScrolled] = useState(false);

  useEffect(() => {
    const onScroll = () => setScrolled(window.scrollY > 8);
    onScroll();
    window.addEventListener('scroll', onScroll, { passive: true });
    return () => window.removeEventListener('scroll', onScroll);
  }, []);

  const links = [
    { href: '/', label: t.navHome, shortFr: 'Accueil', shortEn: 'Home', Icon: HomeIcon },
    { href: '/check', label: t.navCheck, shortFr: 'Abonnement', shortEn: 'My sub', Icon: SearchIcon },
    { href: '/plans', label: t.navPlans, shortFr: 'Formules', shortEn: 'Plans', Icon: CalendarIcon },
    { href: '/trainers', label: t.navTrainers, shortFr: 'Coachs', shortEn: 'Coaches', Icon: UsersIcon },
    { href: '/schedule', label: t.navSchedule, shortFr: 'Planning', shortEn: 'Schedule', Icon: ClockIcon },
    { href: '/announcements', label: t.navNews, shortFr: 'Actualités', shortEn: 'News', Icon: MegaphoneIcon },
  ];

  const isActive = (href: string) => (href === '/' ? pathname === '/' : pathname?.startsWith(href));

  return (
    <>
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
                  <l.Icon size={16} /> {l.label}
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
          </div>
        </div>
      </header>

      <nav className="tabbar" aria-label="Mobile">
        {links.map((l) => (
          <Link key={l.href} href={l.href} className={isActive(l.href) ? 'active' : undefined}>
            <l.Icon size={20} />
            <span>{lang === 'fr' ? l.shortFr : l.shortEn}</span>
          </Link>
        ))}
      </nav>
    </>
  );
}
