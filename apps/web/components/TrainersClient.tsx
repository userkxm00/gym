'use client';

import { useLang } from './LanguageProvider';
import { initials, localize, type Trainer } from '@/lib/data';
import { UsersIcon } from './icons';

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
            {trainers.map((tr) => (
              <div className="card trainer-card" key={tr.id}>
                <div className="avatar-wrap">
                  <div className="avatar">
                    {tr.photoUrl ? (
                      // eslint-disable-next-line @next/next/no-img-element
                      <img src={tr.photoUrl} alt={tr.fullName} />
                    ) : (
                      initials(tr.fullName)
                    )}
                  </div>
                </div>
                <h3 style={{ justifyContent: 'center' }}>{tr.fullName}</h3>
                <div className="spec">{localize(tr.specialtiesEn, tr.specialtiesFr, lang)}</div>
                <p>{localize(tr.bioEn, tr.bioFr, lang)}</p>
              </div>
            ))}
          </div>
        )}
      </section>
    </div>
  );
}
