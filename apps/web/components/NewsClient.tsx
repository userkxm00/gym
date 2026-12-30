'use client';

import { useLang } from './LanguageProvider';
import { localize, type Announcement } from '@/lib/data';
import { localeFor } from '@/lib/i18n';
import { CalendarIcon, MegaphoneIcon } from './icons';

export default function NewsClient({ announcements }: { announcements: Announcement[] }) {
  const { lang, t } = useLang();

  const fmtDate = (iso: string | null) => {
    if (!iso) return '';
    try {
      return new Intl.DateTimeFormat(localeFor(lang), { dateStyle: 'medium' }).format(new Date(iso));
    } catch {
      return '';
    }
  };

  return (
    <div className="container">
      <div className="page-head">
        <h1>
          <span className="page-icon"><MegaphoneIcon size={26} /></span> {t.newsTitle}
        </h1>
        <p>{t.newsSubtitle}</p>
      </div>

      <section className="section" style={{ paddingTop: 0 }}>
        {announcements.length === 0 ? (
          <div className="empty">{t.newsEmpty}</div>
        ) : (
          <div className="grid-2 reveal">
            {announcements.map((a) => (
              <article className="card news-card" key={a.id}>
                {a.publishedAt && (
                  <span className="news-date">
                    <CalendarIcon size={15} /> {fmtDate(a.publishedAt)}
                  </span>
                )}
                <h3>{localize(a.titleEn, a.titleFr, lang)}</h3>
                <p>{localize(a.bodyEn, a.bodyFr, lang)}</p>
              </article>
            ))}
          </div>
        )}
      </section>
    </div>
  );
}
