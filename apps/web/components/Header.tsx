'use client';

import { useEffect, useRef, useState } from 'react';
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

  // Liquid-glass sliding indicator: a filled capsule that springs
  // (overshoot easing in CSS) to whichever link is active.
  const navRef = useRef<HTMLElement>(null);
  const tabRef = useRef<HTMLElement>(null);
  const [ind, setInd] = useState<{ x: number; y: number; w: number; h: number } | null>(null);
  const [tabInd, setTabInd] = useState<{ x: number; y: number; w: number; h: number } | null>(null);

  useEffect(() => {
    const place = (root: HTMLElement | null, set: typeof setInd) => {
      const active = root?.querySelector('a.active') as HTMLElement | null;
      if (root && active && active.offsetWidth > 0) {
        set({ x: active.offsetLeft, y: active.offsetTop, w: active.offsetWidth, h: active.offsetHeight });
      }
    };
    const measure = () => {
      place(navRef.current, setInd);
      place(tabRef.current, setTabInd);
    };
    measure();
    const t = window.setTimeout(measure, 350);
    if (document.fonts?.ready) document.fonts.ready.then(measure).catch(() => undefined);
    window.addEventListener('resize', measure);
    return () => {
      window.clearTimeout(t);
      window.removeEventListener('resize', measure);
    };
  }, [pathname, lang]);

  const links = [
    { href: '/', label: t.navHome, shortFr: 'Accueil', shortEn: 'Home', shortAr: 'الرئيسية', shortEs: 'Inicio', shortDe: 'Start', Icon: HomeIcon },
    { href: '/check', label: t.navCheck, shortFr: 'Abonnement', shortEn: 'My sub', shortAr: 'اشتراكي', shortEs: 'Mi sub', shortDe: 'Mein Abo', Icon: SearchIcon },
    { href: '/plans', label: t.navPlans, shortFr: 'Formules', shortEn: 'Plans', shortAr: 'الخطط', shortEs: 'Planes', shortDe: 'Tarife', Icon: CalendarIcon },
    { href: '/trainers', label: t.navTrainers, shortFr: 'Coachs', shortEn: 'Coaches', shortAr: 'المدربون', shortEs: 'Equipo', shortDe: 'Trainer', Icon: UsersIcon },
    { href: '/schedule', label: t.navSchedule, shortFr: 'Planning', shortEn: 'Schedule', shortAr: 'الجدول', shortEs: 'Horario', shortDe: 'Stundenplan', Icon: ClockIcon },
    { href: '/book', label: t.navBook, shortFr: 'Réserver', shortEn: 'Book', shortAr: 'احجز', shortEs: 'Reservar', shortDe: 'Buchen', Icon: DumbbellIcon },
    { href: '/exercises', label: t.navExercises, shortFr: 'Exercices', shortEn: 'Exercises', shortAr: 'التمارين', shortEs: 'Ejercicios', shortDe: 'Übungen', Icon: DumbbellIcon },
    { href: '/announcements', label: t.navNews, shortFr: 'Actualités', shortEn: 'News', shortAr: 'الأخبار', shortEs: 'Noticias', shortDe: 'Neuigkeiten', Icon: MegaphoneIcon },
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

            <nav ref={navRef} className={`nav-links${ind ? ' has-ind' : ''}`} aria-label="Main">
              {ind && (
                <span
                  className="nav-indicator"
                  aria-hidden="true"
                  style={{ transform: `translate(${ind.x}px, ${ind.y}px)`, width: ind.w, height: ind.h }}
                />
              )}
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
              <button type="button" className={lang === 'ar' ? 'active' : ''} onClick={() => setLang('ar')}>
                AR
              </button>
              <button type="button" className={lang === 'es' ? 'active' : ''} onClick={() => setLang('es')}>
                ES
              </button>
              <button type="button" className={lang === 'de' ? 'active' : ''} onClick={() => setLang('de')}>
                DE
              </button>
            </div>

            <ThemeControls />
          </div>
        </div>
      </header>

      <nav ref={tabRef} className={`tabbar${tabInd ? ' has-ind' : ''}`} aria-label="Mobile">
        {tabInd && (
          <span
            className="tab-indicator"
            aria-hidden="true"
            style={{ transform: `translate(${tabInd.x}px, ${tabInd.y}px)`, width: tabInd.w, height: tabInd.h }}
          />
        )}
        {links.map((l) => (
          <Link key={l.href} href={l.href} className={isActive(l.href) ? 'active' : undefined}>
            <l.Icon size={20} />
            <span>{lang === 'fr' ? l.shortFr : lang === 'en' ? l.shortEn : lang === 'es' ? l.shortEs : lang === 'de' ? l.shortDe : l.shortAr}</span>
          </Link>
        ))}
      </nav>
    </>
  );
}
