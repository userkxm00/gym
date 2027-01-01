'use client';

import { useMemo, useState } from 'react';
import { useLang } from './LanguageProvider';
import { fmtTime, localize, weekdayName, type GymClass } from '@/lib/data';
import { localeFor } from '@/lib/i18n';
import { CalendarIcon, ClockIcon, MapPinIcon, SparkleIcon, UsersIcon } from './icons';

type DayFilter = number | 'all';

export default function ScheduleClient({ classes, bookedCounts }: { classes: GymClass[]; bookedCounts?: Record<string, number> }) {
  const { lang, t } = useLang();

  const byDay = useMemo(() => {
    const map = new Map<number, GymClass[]>();
    for (const c of classes) {
      const arr = map.get(c.dayOfWeek) ?? [];
      arr.push(c);
      map.set(c.dayOfWeek, arr);
    }
    return [...map.entries()].sort((a, b) => a[0] - b[0]);
  }, [classes]);

  const todayIdx = useMemo(() => {
    const names = ['Sun', 'Mon', 'Tue', 'Wed', 'Thu', 'Fri', 'Sat'];
    const wd = new Intl.DateTimeFormat('en-US', { weekday: 'short' }).format(new Date());
    const js = names.indexOf(wd);
    return js === 0 ? 6 : Math.max(0, js - 1);
  }, []);

  const nowHHMM = useMemo(() => {
    try {
      return new Intl.DateTimeFormat('en-GB', { hour: '2-digit', minute: '2-digit', hour12: false }).format(new Date());
    } catch {
      return '00:00';
    }
  }, []);

  const [selected, setSelected] = useState<DayFilter>(() =>
    classes.some((c) => c.dayOfWeek === todayIdx) ? todayIdx : 'all',
  );

  const visible = selected === 'all' ? byDay : byDay.filter(([d]) => d === selected);
  const todayGroup = byDay.find(([d]) => d === todayIdx)?.[1] ?? [];
  const nextId = todayGroup.find((c) => fmtTime(c.startTime) > nowHHMM)?.id;
  const showNext = selected === 'all' || selected === todayIdx;

  const shortDay = (day: number) =>
    new Intl.DateTimeFormat(localeFor(lang), { weekday: 'short', timeZone: 'UTC' }).format(
      new Date(Date.UTC(2024, 0, 1 + day)),
    );

  return (
    <div className="container">
      <div className="page-head">
        <h1>
          <span className="page-icon"><CalendarIcon size={26} /></span> {t.scheduleTitle}
        </h1>
        <p>{t.scheduleSubtitle}</p>
      </div>

      <section className="section timeline" style={{ paddingTop: 0, maxWidth: 860, margin: '0 auto' }}>
        {byDay.length === 0 ? (
          <div className="empty">{t.scheduleEmpty}</div>
        ) : (
          <>
            <div className="day-pills" role="tablist" aria-label={t.scheduleTitle}>
              <button
                type="button"
                role="tab"
                aria-selected={selected === 'all'}
                className={`day-pill${selected === 'all' ? ' active' : ''}`}
                onClick={() => setSelected('all')}
              >
                {t.allWeek}
              </button>
              {byDay.map(([day, dayClasses]) => (
                <button
                  key={day}
                  type="button"
                  role="tab"
                  aria-selected={selected === day}
                  className={`day-pill${selected === day ? ' active' : ''}${day === todayIdx ? ' is-today' : ''}`}
                  onClick={() => setSelected(day)}
                >
                  {shortDay(day)}
                  <span className="day-pill-count">{dayClasses.length}</span>
                </button>
              ))}
            </div>

            {visible.map(([day, dayClasses]) => (
              <div className={day === todayIdx ? 'schedule-day today' : 'schedule-day'} key={day}>
                <h3>
                  <span className="card-icon" style={{ width: 36, height: 36, borderRadius: 11, display: 'grid', placeItems: 'center', background: 'linear-gradient(135deg, var(--primary), color-mix(in srgb, var(--primary) 55%, #22d3ee))' }}>
                    <CalendarIcon size={18} />
                  </span>
                  {weekdayName(day, lang)}{day === todayIdx && (<span className="chip today-badge" style={{ marginInlineStart: 4 }}>{lang === 'fr' ? "Aujourd'hui" : lang === 'en' ? 'Today' : lang === 'es' ? 'Hoy' : lang === 'de' ? 'Heute' : 'اليوم'}</span>)}
                </h3>
                {dayClasses.map((c) => {
                  const isNext = showNext && c.id === nextId;
                  const booked = bookedCounts?.[c.id];
                  return (
                    <div className={isNext ? 'schedule-row next' : 'schedule-row'} key={c.id}>
                      <span className="time">
                        <ClockIcon size={16} /> {fmtTime(c.startTime)}–{fmtTime(c.endTime)}
                      </span>
                      <span className="title">{localize(c.titleEn, c.titleFr, lang)}</span>
                      {isNext && (
                        <span className="chip next-badge">
                          <SparkleIcon size={12} /> {t.nextClass} · {fmtTime(c.startTime)}
                        </span>
                      )}
                      {c.trainerName && (
                        <span className="meta">
                          <UsersIcon size={15} /> {c.trainerName}
                        </span>
                      )}
                      {c.room && (
                        <span className="meta">
                          <MapPinIcon size={15} /> {t.room} {c.room}
                        </span>
                      )}
                      {c.capacity != null && c.capacity > 0 && (
                        <span className="meta">{c.capacity} {t.placesWord}</span>
                      )}
                      {c.capacity != null && c.capacity > 0 && booked !== undefined && (
                        <span className="meta" style={{ color: c.capacity - booked <= 0 ? '#f87171' : '#4ade80' }}>
                          {c.capacity - booked <= 0
                            ? (lang === 'fr' ? 'Complet à la prochaine séance' : lang === 'en' ? 'Full at next session' : lang === 'es' ? 'Completo en la próxima sesión' : lang === 'de' ? 'Ausgebucht bis zur nächsten Einheit' : 'ممتلئ عند الحصة القادمة')
                            : `${c.capacity - booked} ${t.placesWord} ${lang === 'fr' ? 'restantes' : lang === 'en' ? 'left' : lang === 'es' ? 'restantes' : lang === 'de' ? 'frei' : 'متبقية'}`}
                        </span>
                      )}
                    </div>
                  );
                })}
              </div>
            ))}
          </>
        )}
      </section>
    </div>
  );
}
