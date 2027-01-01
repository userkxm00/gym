'use client';

import { useMemo, useState } from 'react';
import { useLang } from './LanguageProvider';
import { createBooking, localize, nextClassDate, type GymClass } from '@/lib/data';
import { CalendarIcon, SparkleIcon } from './icons';

export default function BookingForm({ classes, timeZone }: { classes: GymClass[]; timeZone: string }) {
  const { lang, t } = useLang();
  const [kind, setKind] = useState<'trial' | 'class'>('trial');
  const [name, setName] = useState('');
  const [phone, setPhone] = useState('');
  const [email, setEmail] = useState('');
  const [message, setMessage] = useState('');
  const [classId, setClassId] = useState(classes[0]?.id ?? '');
  const [date, setDate] = useState('');
  const [state, setState] = useState<'idle' | 'sending' | 'done' | 'error'>('idle');

  const selectedClass = useMemo(() => classes.find((c) => c.id === classId), [classes, classId]);
  const effectiveDate =
    date === '' && selectedClass ? nextClassDate(selectedClass.dayOfWeek, timeZone) : date;
  const todayStr = new Date().toISOString().slice(0, 10);

  async function onSubmit(e: React.FormEvent) {
    e.preventDefault();
    if (!name.trim() || !phone.trim()) {
      setState('error');
      return;
    }
    setState('sending');
    const ok = await createBooking({
      kind,
      name: name.trim(),
      phone: phone.trim(),
      email: email.trim(),
      message: message.trim(),
      classTitle:
        kind === 'class' && selectedClass
          ? localize(selectedClass.titleEn, selectedClass.titleFr, lang)
          : '',
      bookingDate: kind === 'class' ? effectiveDate : '',
    });
    setState(ok ? 'done' : 'error');
  }

  function reset() {
    setState('idle');
    setName('');
    setPhone('');
    setEmail('');
    setMessage('');
  }

  return (
    <div className="container">
      <div className="page-head">
        <h1>
          <span className="page-icon">
            <CalendarIcon size={26} />
          </span>{' '}
          {t.bookTitle}
        </h1>
        <p>{t.bookIntro}</p>
      </div>

      <div className="check-wrap">
        <section className="section" style={{ paddingTop: 0 }}>
          {state === 'done' ? (
            <div className="card" style={{ padding: 36, textAlign: 'center' }}>
              <div style={{ display: 'grid', placeItems: 'center', marginBottom: 12 }}>
                <SparkleIcon size={40} />
              </div>
              <p style={{ fontSize: 17, marginBottom: 18 }}>{t.bookSuccess}</p>
              <button type="button" className="btn btn-primary" onClick={reset}>
                {t.bookAgain}
              </button>
            </div>
          ) : (
            <form className="check-form" onSubmit={onSubmit} style={{ display: 'grid', gap: 14 }}>
              <div className="booking-kind">
                <button
                  type="button"
                  className={kind === 'trial' ? 'btn btn-primary' : 'btn'}
                  onClick={() => setKind('trial')}
                >
                  {t.bookKindTrial}
                </button>
                <button
                  type="button"
                  className={kind === 'class' ? 'btn btn-primary' : 'btn'}
                  onClick={() => setKind('class')}
                >
                  {t.bookKindClass}
                </button>
              </div>

              <div>
                <label htmlFor="bk-name">{t.bookName}</label>
                <input
                  id="bk-name"
                  type="text"
                  value={name}
                  onChange={(e) => setName(e.target.value)}
                  required
                  autoComplete="name"
                />
              </div>
              <div>
                <label htmlFor="bk-phone">{t.bookPhone}</label>
                <input
                  id="bk-phone"
                  type="tel"
                  value={phone}
                  onChange={(e) => setPhone(e.target.value)}
                  required
                  autoComplete="tel"
                  inputMode="tel"
                />
              </div>
              <div>
                <label htmlFor="bk-email">{t.bookEmail}</label>
                <input
                  id="bk-email"
                  type="email"
                  value={email}
                  onChange={(e) => setEmail(e.target.value)}
                  autoComplete="email"
                />
              </div>

              {kind === 'class' && (
                <>
                  <div>
                    <label htmlFor="bk-class">{t.bookClass}</label>
                    <select
                      id="bk-class"
                      value={classId}
                      onChange={(e) => {
                        setClassId(e.target.value);
                        setDate('');
                      }}
                    >
                      {classes.map((c) => (
                        <option key={c.id} value={c.id}>
                          {localize(c.titleEn, c.titleFr, lang)} — {c.startTime}
                        </option>
                      ))}
                    </select>
                  </div>
                  <div>
                    <label htmlFor="bk-date">{t.bookDate}</label>
                    <input
                      id="bk-date"
                      type="date"
                      value={effectiveDate}
                      min={todayStr}
                      onChange={(e) => setDate(e.target.value)}
                    />
                  </div>
                </>
              )}

              <div>
                <label htmlFor="bk-message">{t.bookMessage}</label>
                <textarea
                  id="bk-message"
                  value={message}
                  onChange={(e) => setMessage(e.target.value)}
                />
              </div>

              {state === 'error' && <p className="demo-hint">{t.bookError}</p>}

              <button type="submit" className="btn btn-primary" disabled={state === 'sending'}>
                {state === 'sending' ? t.bookSending : t.bookSubmit}
              </button>
            </form>
          )}
        </section>
      </div>
    </div>
  );
}
