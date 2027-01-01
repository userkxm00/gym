'use client';

import Link from 'next/link';
import { useLang } from './LanguageProvider';
import { initials, localize, type Trainer } from '@/lib/data';
import { ArrowRightIcon, DumbbellIcon, UsersIcon } from './icons';

export default function TrainersClient({ trainers }: { trainers: Trainer[] }) {
  const { lang, t } = useLang();

  return (
    <div className="container">
      <div className="page-head">
        <h1>
          <span className="page-icon"><UsersIcon size={26} /></span> {t.trainersTitle}
        </h1>
        <p>{t.trainersSubtitle}</p>
      </div>

      <section className="section" style={{ paddingTop: 0 }}>
        {trainers.length === 0 ? (
          <div className="empty">{t.trainersEmpty}</div>
        ) : (
          <div className="grid-3 reveal">
            {trainers.map((tr) => {
              const specs = localize(tr.specialtiesEn, tr.specialtiesFr, lang)
                .split(',')
                .map((s) => s.trim())
                .filter(Boolean);
              const bio = localize(tr.bioEn, tr.bioFr, lang);
              return (
                <div className="card trainer-card trainer-pro" key={tr.id}>
                  <div className="trainer-photo">
                    {tr.photoUrl ? (
                      // eslint-disable-next-line @next/next/no-img-element
                      <img src={tr.photoUrl} alt={tr.fullName} />
                    ) : (
                      <>
                        <span className="trainer-photo-initials">{initials(tr.fullName)}</span>
                        <span className="trainer-photo-dumbbell" aria-hidden="true"><DumbbellIcon size={72} /></span>
                      </>
                    )}
                    <span className="trainer-photo-veil" aria-hidden="true" />
                  </div>
                  <div className="trainer-body">
                    <h3>{tr.fullName}</h3>
                    {specs.length > 0 && (
                      <div className="spec-chips">
                        {specs.map((s) => (
                          <span className="chip" key={s}>{s}</span>
                        ))}
                      </div>
                    )}
                    {bio && <p>{bio}</p>}
                    <Link href="/schedule" className="trainer-link">
                      {t.trainerClasses} <ArrowRightIcon size={14} />
                    </Link>
                  </div>
                </div>
              );
            })}
          </div>
        )}
      </section>
    </div>
  );
}
