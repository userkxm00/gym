'use client';

import Link from 'next/link';
import { useLang } from './LanguageProvider';
import StatusBadge from './StatusBadge';
import CountUp from './CountUp';
import {
  fmtMoney,
  fmtTime,
  localize,
  weekdayName,
  whatsappLink,
  type Announcement,
  type GymClass,
  type GymSettings,
  type Plan,
} from '@/lib/data';
import {
  ArrowRightIcon,
  CalendarIcon,
  ClockIcon,
  MapPinIcon,
  MegaphoneIcon,
  WhatsAppIcon,
  PhoneIcon,
  SearchIcon,
  ShieldIcon,
  SparkleIcon,
  UsersIcon,
} from './icons';

interface Props {
  settings: GymSettings;
  plans: Plan[];
  announcement: Announcement | null;
  initialOpen: boolean;
  todayClasses: GymClass[];
  todayIndex: number;
  trainersCount: number;
  classesCount: number;
}

export default function HomeClient({ settings, plans, announcement, initialOpen, todayClasses, todayIndex, trainersCount, classesCount }: Props) {
  const galleryImages = [
    settings.heroImageUrl,
    'https://images.unsplash.com/photo-1534438327276-14e5300c3a48?q=80&w=900&auto=format&fit=crop',
    'https://images.unsplash.com/photo-1571902943202-507ec2618e8f?q=80&w=900&auto=format&fit=crop',
    'https://images.unsplash.com/photo-1517836357463-d25dfeac3438?q=80&w=900&auto=format&fit=crop',
    'https://images.unsplash.com/photo-1583454110551-21f2fa2afe61?q=80&w=900&auto=format&fit=crop',
    'https://images.unsplash.com/photo-1541534741688-6078c6bfb5c5?q=80&w=900&auto=format&fit=crop',
  ].filter(Boolean);
  const { lang, t } = useLang();
  const tagline = localize(settings.taglineEn, settings.taglineFr, lang);
  const wa = whatsappLink(settings);

  const marqueeItems = [
    settings.name,
    `${fmtTime(settings.opensAt)} — ${fmtTime(settings.closesAt)}`,
    initialOpen ? t.open : t.closed,
    lang === 'fr' ? 'Coachs certifiés' : lang === 'en' ? 'Certified coaches' : lang === 'es' ? 'Entrenadores certificados' : lang === 'de' ? 'Zertifizierte Trainer' : 'مدربون معتمدون',
    lang === 'fr' ? 'Vérification en ligne' : lang === 'en' ? 'Online check' : lang === 'es' ? 'Verificación en línea' : lang === 'de' ? 'Online-Prüfung' : 'تحقق عبر الإنترنت',
    lang === 'fr' ? 'Formules pour tous' : lang === 'en' ? 'Plans for everyone' : lang === 'es' ? 'Planes para todos' : lang === 'de' ? 'Tarife für alle' : 'خطط للجميع',
  ];

  const stats = [
    { value: plans.length, label: t.statPlans },
    { value: trainersCount, label: t.statCoaches },
    { value: classesCount, label: t.statClasses },
  ].filter((s) => s.value > 0);

  return (
    <>
      <section
        className="hero"
        style={
          settings.heroImageUrl
            ? {
                backgroundImage: `linear-gradient(rgba(2,6,23,.72), rgba(2,6,23,.72)), url(${settings.heroImageUrl})`,
                backgroundSize: 'cover',
                backgroundPosition: 'center',
              }
            : undefined
        }
      >
        <div className="hero-orb a" aria-hidden="true" />
        <div className="hero-orb b" aria-hidden="true" />
        <div className="hero-ring r1" aria-hidden="true" />
        <div className="hero-ring r2" aria-hidden="true" />
        <div className="container">
          <span className="hero-badge hero-anim">
            <SparkleIcon size={15} /> {t.heroBadge}
          </span>
          <h1 className="hero-anim-d1"><span className="accent">{settings.name}</span></h1>
          {tagline && <p className="lead hero-anim-d2">{tagline}</p>}
          <div className="hero-actions hero-anim-d3">
            <Link href="/check" className="btn btn-primary">
              <SearchIcon size={19} /> {t.ctaCheck}
            </Link>
            <Link href="/plans" className="btn">
              <CalendarIcon size={19} /> {t.ctaPlans}
            </Link>
          </div>
          <div className="feature-chips hero-anim-d3">
            <span className="fchip"><ClockIcon size={15} /> {fmtTime(settings.opensAt)} — {fmtTime(settings.closesAt)}</span>
            <span className="fchip"><ShieldIcon size={15} /> {lang === 'fr' ? 'Vérification privée par téléphone' : lang === 'en' ? 'Private phone check' : lang === 'es' ? 'Verificación privada por teléfono' : lang === 'de' ? 'Private Prüfung per Telefon' : 'تحقق خاص عبر الهاتف'}</span>
            <span className="fchip"><SparkleIcon size={15} /> {lang === 'fr' ? 'Coachs, cours et offres en un lieu' : lang === 'en' ? 'Coaches, classes and offers in one place' : lang === 'es' ? 'Entrenadores, clases y ofertas en un solo lugar' : lang === 'de' ? 'Trainer, Kurse und Angebote an einem Ort' : 'مدربون وحصص وعروض في مكان واحد'}</span>
          </div>
          <div className="hero-status hero-anim-d3">
            <StatusBadge settings={settings} initialOpen={initialOpen} />
          </div>
        </div>
      </section>

      <div className="marquee" aria-hidden="true">
        <div className="marquee-track">
          {[0, 1].map((copy) => (
            <div className="marquee-group" key={copy}>
              {marqueeItems.map((item, i) => (
                <span className="marquee-item" key={i}>
                  {item} <SparkleIcon size={13} />
                </span>
              ))}
            </div>
          ))}
        </div>
      </div>

      <section className="section">
        <div className="container grid-3 reveal">
          <div className="card">
            <h3>
              <span className="card-icon"><ClockIcon size={19} /></span> {t.hoursTitle}
            </h3>
            <p className="big">
              {fmtTime(settings.opensAt)} — {fmtTime(settings.closesAt)}
            </p>
            <p>
              {t.hoursToday} : {initialOpen ? t.open : t.closed}
            </p>
          </div>

          <div className="card">
            <h3>
              <span className="card-icon"><MapPinIcon size={19} /></span> {t.locationTitle}
            </h3>
            <p className="big" style={{ fontSize: 18 }}>{settings.address || '—'}</p>
            {settings.googleMapsUrl && (
              <p>
                <a href={settings.googleMapsUrl} target="_blank" rel="noreferrer" style={{ display: 'inline-flex', gap: 7, alignItems: 'center', fontWeight: 700 }}>
                  {t.getDirections} <ArrowRightIcon size={16} />
                </a>
              </p>
            )}
          </div>

          <div className="card">
            <h3>
              <span className="card-icon"><PhoneIcon size={19} /></span> {t.contactTitle}
            </h3>
            <p className="big" style={{ fontSize: 18 }}>{settings.phone || '—'}</p>
            <p style={{ display: 'flex', gap: 8, flexWrap: 'wrap' }}>
              {settings.phone && (
                <a className="btn" href={`tel:${settings.phone.replace(/\s/g, '')}`} style={{ padding: '9px 16px', fontSize: 14 }}>
                  <PhoneIcon size={16} /> {t.callUs}
                </a>
              )}
              {wa !== '#' && (
                <a className="btn btn-whatsapp" href={wa} target="_blank" rel="noreferrer" style={{ padding: '9px 16px', fontSize: 14 }}>
                  <WhatsAppIcon size={17} /> {t.whatsappUs}
                </a>
              )}
            </p>
          </div>
        </div>
      </section>

      {stats.length > 0 && (
        <section className="section" style={{ paddingTop: 0 }}>
          <div className="container">
            <div className={`stats-strip cols-${stats.length} reveal`}>
              {stats.map((s) => (
                <div className="stat-item" key={s.label}>
                  <div className="stat-num">
                    <CountUp value={s.value} />
                  </div>
                  <div className="stat-label">{s.label}</div>
                </div>
              ))}
            </div>
          </div>
        </section>
      )}

      {todayClasses.length > 0 && (
        <section className="section" style={{ paddingTop: 0 }}>
          <div className="container" style={{ maxWidth: 780, margin: '0 auto' }}>
            <div className="schedule-day" style={{ marginBottom: 0 }}>
              <h3>
                <span className="card-icon" style={{ width: 36, height: 36, borderRadius: 11 }}>
                  <CalendarIcon size={18} />
                </span>
                {lang === 'fr' ? "Cours aujourd'hui" : lang === 'en' ? "Today's classes" : lang === 'es' ? 'Clases de hoy' : lang === 'de' ? 'Kurse heute' : 'حصص اليوم'} · {weekdayName(todayIndex, lang)}
                <Link href="/schedule" className="chip" style={{ marginInlineStart: 'auto' }}>
                  {t.navSchedule} <ArrowRightIcon size={14} />
                </Link>
              </h3>
              {todayClasses.map((c) => (
                <div className="schedule-row" key={c.id}>
                  <span className="time">
                    <ClockIcon size={16} /> {fmtTime(c.startTime)}–{fmtTime(c.endTime)}
                  </span>
                  <span className="title">{localize(c.titleEn, c.titleFr, lang)}</span>
                  {c.trainerName && (
                    <span className="meta">
                      <UsersIcon size={15} /> {c.trainerName}
                    </span>
                  )}
                </div>
              ))}
            </div>
          </div>
        </section>
      )}

      {announcement && (
        <section className="section" style={{ paddingTop: 0 }}>
          <div className="container">
            <div className="card" style={{ display: 'flex', gap: 16, alignItems: 'flex-start' }}>
              <span className="card-icon" style={{ width: 46, height: 46, borderRadius: 14, display: 'grid', placeItems: 'center', background: 'linear-gradient(135deg, var(--primary), color-mix(in srgb, var(--primary) 55%, #22d3ee))', flex: 'none' }}>
                <MegaphoneIcon size={22} />
              </span>
              <div>
                <span className="chip today-badge" style={{ marginBottom: 8 }}>
                  <SparkleIcon size={13} /> {t.newBadge}
                </span>
                <h3 style={{ margin: '2px 0 6px' }}>{localize(announcement.titleEn, announcement.titleFr, lang)}</h3>
                <p>{localize(announcement.bodyEn, announcement.bodyFr, lang)}</p>
              </div>
            </div>
          </div>
        </section>
      )}

      <section className="section" style={{ paddingTop: 0 }}>
        <div className="container">
          <div className="eyebrow">{lang === 'fr' ? 'Rejoignez le club' : lang === 'en' ? 'Join the club' : lang === 'es' ? 'Únete al club' : lang === 'de' ? 'Tritt dem Club bei' : 'انضم إلى النادي'}</div>
          <h2 style={{ fontSize: 30, letterSpacing: '-0.02em', margin: '0 0 20px', display: 'flex', alignItems: 'center', gap: 12, flexWrap: 'wrap' }}>
            {t.navPlans}
            <Link href="/plans" className="chip" style={{ marginInlineStart: 'auto' }}>
              {t.ctaPlans} <ArrowRightIcon size={14} />
            </Link>
          </h2>
          <div className="grid-3 reveal">
            {plans.slice(0, 3).map((p, i) => (
              <div className={i === 1 ? 'card plan-card featured' : 'card plan-card'} key={p.id}>
                {i === 1 && (
                  <span className="plan-ribbon">
                    <SparkleIcon size={13} /> {t.mostPopular}
                  </span>
                )}
                <h3 style={{ marginTop: 6 }}>{localize(p.nameEn, p.nameFr, lang)}</h3>
                <div className="plan-price">{fmtMoney(p.price, settings.currency, lang)}</div>
                {p.durationDays > 0 && (
                  <div className="plan-perday">
                    ≈ {fmtMoney(Math.round(p.price / p.durationDays), settings.currency, lang)} {t.perDay}
                  </div>
                )}
                <p>{localize(p.descriptionEn, p.descriptionFr, lang)}</p>
                <div style={{ display: 'flex', gap: 8, flexWrap: 'wrap', marginTop: 6 }}>
                  <span className="chip">
                    <CalendarIcon size={14} /> {p.durationDays} {t.daysWord}
                  </span>
                  {p.sessionsCount ? (
                    <span className="chip">{p.sessionsCount} {t.sessionsWord}</span>
                  ) : (
                    <span className="chip">{t.unlimited}</span>
                  )}
                </div>
              </div>
            ))}
          </div>
        </div>
      </section>

      <section className="section" style={{ paddingTop: 0 }}>
        <div className="container">
          <div className="eyebrow">{lang === 'fr' ? 'Galerie' : lang === 'en' ? 'Gallery' : lang === 'es' ? 'Galería' : lang === 'de' ? 'Galerie' : 'المعرض'}</div>
          <h2 style={{ fontSize: 30, letterSpacing: '-0.02em', margin: '0 0 20px' }}>{t.galleryTitle}</h2>
          <div className="gallery-grid">
            {galleryImages.map((src, i) => (
              <img key={i} src={src} alt="" loading="lazy" />
            ))}
          </div>
        </div>
      </section>

      <section className="section" style={{ paddingTop: 0 }}>
        <div className="container">
          <div className="card" style={{ padding: 32, textAlign: 'center' }}>
            <h2 style={{ marginTop: 0 }}>{t.bookCtaTitle}</h2>
            <p style={{ color: 'var(--muted)' }}>{t.bookCtaText}</p>
            <Link href="/book" className="btn btn-primary">
              {t.bookCtaButton} <ArrowRightIcon size={15} />
            </Link>
          </div>
        </div>
      </section>
    </>
  );
}
