'use client';

import { useLang } from './LanguageProvider';
import { fmtMoney, localize, type Plan } from '@/lib/data';
import { CalendarIcon, CreditCardIcon, SparkleIcon } from './icons';

export default function PlansClient({ plans, currency, paymentLink }: { plans: Plan[]; currency: string; paymentLink?: string }) {
  const { lang, t } = useLang();
  const featuredId = plans.reduce<string | null>(
    (best, p) =>
      best === null || p.durationDays > (plans.find((x) => x.id === best)?.durationDays ?? 0) ? p.id : best,
    null,
  );

  return (
    <div className="container">
      <div className="page-head">
        <h1>
          <span className="page-icon"><CreditCardIcon size={26} /></span> {t.plansTitle}
        </h1>
        <p>{t.plansSubtitle}</p>
      </div>

      <section className="section" style={{ paddingTop: 0 }}>
        {plans.length === 0 ? (
          <div className="empty">{t.plansEmpty}</div>
        ) : (
          <div className="grid-2 reveal">
            {plans.map((p) => (
              <div className={p.id === featuredId ? 'card plan-card featured' : 'card plan-card'} key={p.id}>
                {p.id === featuredId && (
                  <span className="plan-ribbon">
                    <SparkleIcon size={13} /> {t.mostPopular}
                  </span>
                )}
                <h3 style={{ marginTop: 6, fontSize: 21 }}>{localize(p.nameEn, p.nameFr, lang)}</h3>
                <div className="plan-price">
                  {fmtMoney(p.price, currency, lang)}
                  <small> / {p.durationDays} {t.daysWord}</small>
                </div>
                {p.durationDays > 0 && (
                  <div className="plan-perday">
                    ≈ {fmtMoney(Math.round(p.price / p.durationDays), currency, lang)} {t.perDay}
                  </div>
                )}
                <p>{localize(p.descriptionEn, p.descriptionFr, lang)}</p>
                <div style={{ display: 'flex', gap: 8, flexWrap: 'wrap', marginTop: 4 }}>
                  <span className="chip">
                    <CalendarIcon size={14} /> {p.durationDays} {t.daysWord}
                  </span>
                  {p.sessionsCount ? (
                    <span className="chip">
                      <CreditCardIcon size={14} /> {p.sessionsCount} {t.sessionsWord}
                    </span>
                  ) : (
                    <span className="chip">
                      <SparkleIcon size={14} /> {t.unlimited}
                    </span>
                  )}
                </div>
                {(p.paymentLink || paymentLink) && (
                  <a className="btn btn-primary plan-pay" href={p.paymentLink || paymentLink} target="_blank" rel="noreferrer">
                    {t.payOnline}
                  </a>
                )}
              </div>
            ))}
          </div>
        )}
      </section>
    </div>
  );
}
