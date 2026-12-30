'use client';

import { useMemo } from 'react';
import { useLang } from './LanguageProvider';
import { fmtTime, localize, weekdayName, type GymClass } from '@/lib/data';
import { CalendarIcon, ClockIcon, MapPinIcon, UsersIcon } from './icons';

export default function ScheduleClient({ classes }: { classes: GymClass[] }) {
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

  return (
    <div className="container">
      <div className="page-head">
        <h1>
          <span className="page-icon"><CalendarIcon size={26} /></span> {t.scheduleTitle}
        </h1>
        <p>{t.scheduleSubtitle}</p>
      </div>

      <section className="section" style={{ paddingTop: 0, maxWidth: 860, margin: '0 auto' }}>
        {byDay.length === 0 ? (
          <div className="empty">{t.scheduleEmpty}</div>
        ) : (
          byDay.map(([day, dayClasses]) => (
            <div className="schedule-day" key={day}>
              <h3>
                <span className="card-icon" style={{ width: 36, height: 36, borderRadius: 11, display: 'grid', placeItems: 'center', background: 'linear-gradient(135deg, var(--primary), color-mix(in srgb, var(--primary) 55%, #22d3ee))' }}>
                  <CalendarIcon size={18} />
                </span>
                {weekdayName(day, lang)}
              </h3>
              {dayClasses.map((c) => (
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
                  {c.room && (
                    <span className="meta">
                      <MapPinIcon size={15} /> {t.room} {c.room}
                    </span>
                  )}
                </div>
              ))}
            </div>
          ))
        )}
      </section>
    </div>
  );
}
