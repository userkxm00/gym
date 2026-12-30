'use client';

import { useCallback, useEffect, useMemo, useRef, useState } from 'react';
import {
  fetchAnnouncements, fetchGym, fetchMember,
  type Announcement, type GymPublic, type MemberStatus,
} from '@/lib/supabase';

const DAYS = ['الاثنين', 'الثلاثاء', 'الأربعاء', 'الخميس', 'الجمعة', 'السبت', 'الأحد'];

function toMinutes(hhmm?: string): number {
  if (!hhmm) return 0;
  const [h, m] = hhmm.split(':').map(Number);
  return (h || 0) * 60 + (m || 0);
}

function fmtDaysLeft(n: number): string {
  if (n < 0) return 'منتهي';
  if (n === 0) return 'ينتهي اليوم';
  if (n === 1) return 'يوم واحد';
  if (n === 2) return 'يومان';
  if (n <= 10) return `${n} أيام`;
  return `${n} يومًا`;
}

function Ring({ value, max, label, sub }: { value: number; max: number; label: string; sub?: string }) {
  const size = 132;
  const r = (size - 14) / 2;
  const c = 2 * Math.PI * r;
  const pct = Math.max(0, Math.min(1, max > 0 ? value / max : 0));
  const color = pct > 0.5 ? 'var(--accent)' : pct > 0.2 ? '#f59e0b' : '#fb7185';
  return (
    <div className="ring" style={{ width: size, height: size }}>
      <svg width={size} height={size} style={{ transform: 'rotate(-90deg)' }}>
        <circle cx={size / 2} cy={size / 2} r={r} fill="none" stroke="var(--line)" strokeWidth={9} />
        <circle
          cx={size / 2} cy={size / 2} r={r} fill="none" stroke={color} strokeWidth={9}
          strokeDasharray={c} strokeDashoffset={c * (1 - pct)} strokeLinecap="round"
          style={{ transition: 'stroke-dashoffset .7s ease' }}
        />
      </svg>
      <div className="ring-label">
        <div style={{ fontSize: '1.55rem', fontWeight: 800, lineHeight: 1 }} className="mono">{label}</div>
        {sub && <div style={{ fontSize: '.68rem', color: 'var(--muted)', marginTop: 4 }}>{sub}</div>}
      </div>
    </div>
  );
}

export default function Portal({ defaultSlug, configured }: { defaultSlug: string; configured: boolean }) {
  const [slug, setSlug] = useState(defaultSlug);
  const [gym, setGym] = useState<GymPublic | null>(null);
  const [announcements, setAnnouncements] = useState<Announcement[]>([]);
  const [loading, setLoading] = useState(true);
  const [code, setCode] = useState('');
  const [phone, setPhone] = useState('');
  const [member, setMember] = useState<MemberStatus | null>(null);
  const [busy, setBusy] = useState(false);
  const [lookupError, setLookupError] = useState<string | null>(null);
  const [now, setNow] = useState(() => new Date());
  const timer = useRef<ReturnType<typeof setInterval> | null>(null);

  // allow ?gym=slug so one deployment can serve several gyms
  useEffect(() => {
    const param = new URLSearchParams(window.location.search).get('gym');
    if (param) setSlug(param.trim().toLowerCase());
  }, []);

  const load = useCallback(async () => {
    if (!configured) {
      setLoading(false);
      return;
    }
    const [g, a] = await Promise.all([fetchGym(slug), fetchAnnouncements(slug)]);
    setGym(g);
    setAnnouncements(a);
    setLoading(false);
  }, [configured, slug]);

  useEffect(() => {
    load();
    timer.current = setInterval(load, 30_000);
    return () => {
      if (timer.current) clearInterval(timer.current);
    };
  }, [load]);

  useEffect(() => {
    const t = setInterval(() => setNow(new Date()), 1000);
    return () => clearInterval(t);
  }, []);

  // brand the page with the gym theme coming from Supabase
  useEffect(() => {
    const theme = gym?.theme;
    if (!theme) return;
    const root = document.documentElement;
    if (theme.accent) root.style.setProperty('--accent', theme.accent);
    if (theme.radius) root.style.setProperty('--radius', `${theme.radius}px`);
    root.setAttribute('data-mode', theme.mode === 'light' ? 'light' : 'dark');
  }, [gym?.theme]);

  const open = gym?.is_open ?? false;
  const opensAt = gym?.open_time ?? '--:--';
  const closesAt = gym?.close_time ?? '--:--';

  const countdown = useMemo(() => {
    const mins = now.getHours() * 60 + now.getMinutes();
    const o = toMinutes(opensAt);
    const c = toMinutes(closesAt);
    if (open) {
      const left = c > o ? c - mins : (c + 1440 - mins) % 1440;
      if (left <= 0) return null;
      const h = Math.floor(left / 60);
      const m = left % 60;
      return h > 0 ? `يُغلق بعد ${h} س ${m} د` : `يُغلق بعد ${m} دقيقة`;
    }
    const until = o > mins ? o - mins : o + 1440 - mins;
    const h = Math.floor(until / 60);
    const m = until % 60;
    return h > 0 ? `يفتح بعد ${h} س ${m} د` : `يفتح بعد ${m} دقيقة`;
  }, [now, open, opensAt, closesAt]);

  const lookup = async (e: React.FormEvent) => {
    e.preventDefault();
    setBusy(true);
    setLookupError(null);
    setMember(null);
    const res = await fetchMember(slug, code.trim(), phone.replace(/\D/g, '').slice(-4));
    setBusy(false);
    if (!res.ok) {
      setLookupError(
        res.error === 'phone_mismatch' ? 'آخر 4 أرقام من الهاتف غير مطابقة'
          : res.error === 'member_not_found' ? 'لم نجد هذا الرمز — راجع استقبال النادي'
          : 'تعذّر التحقق، أعد المحاولة',
      );
      return;
    }
    setMember(res);
  };

  const todayDow = ((now.getDay() + 6) % 7) + 1; // Mon=1 … Sun=7

  if (!configured) {
    return (
      <main className="page">
        <div className="wrap" style={{ paddingTop: 40 }}>
          <div className="card hero">
            <h1 className="hero-title">موقع النادي جاهز للنشر 🚀</h1>
            <p className="hero-sub">أضف متغيرات البيئة التالية في Vercel ثم أعد النشر:</p>
            <pre style={{ background: 'var(--panel-2)', padding: 14, borderRadius: 12, fontSize: '.76rem', overflowX: 'auto', direction: 'ltr', textAlign: 'left' }}>
{`NEXT_PUBLIC_SUPABASE_URL=https://xxxx.supabase.co
NEXT_PUBLIC_SUPABASE_ANON_KEY=eyJhbGciOi...
NEXT_PUBLIC_GYM_SLUG=atlas-gym`}
            </pre>
            <p className="hint">
              ثم شغّل ملف <code>gym_supabase_full.sql</code> في Supabase ▸ SQL Editor، واربط البرنامج من
              الإعدادات ← Supabase.
            </p>
          </div>
        </div>
      </main>
    );
  }

  return (
    <main className="page">
      <div className="wrap">
        <header className="topbar">
          <div className="brand">
            <div className="logo">{(gym?.name ?? 'G').slice(0, 1)}</div>
            <div>
              <div className="brand-name">{gym?.name ?? 'جارٍ التحميل…'}</div>
              <div className="brand-sub">{gym?.city ?? 'الصالة الرياضية'}</div>
            </div>
          </div>
          <div style={{ flex: 1 }} />
          <div className={`pill ${open ? 'open' : 'closed'}`}>
            <span className={`dot ${open ? 'live' : ''}`} />
            {open ? 'مفتوح الآن' : 'مغلق الآن'}
          </div>
        </header>

        <div className="grid grid-2">
          {/* hero */}
          <section className="card hero">
            {loading ? (
              <>
                <div className="skeleton" style={{ width: '55%', height: 26, marginBottom: 12 }} />
                <div className="skeleton" style={{ width: '35%' }} />
              </>
            ) : gym?.ok === false ? (
              <>
                <h1 className="hero-title">لم نجد هذا النادي</h1>
                <p className="hero-sub">تأكد من الرابط أو تواصل مع الإدارة.</p>
              </>
            ) : (
              <>
                <h1 className="hero-title">{open ? 'الصالة مفتوحة 💪' : 'الصالة مغلقة الآن'}</h1>
                <p className="hero-sub">
                  ساعات العمل اليوم: <span className="mono">{opensAt} — {closesAt}</span>
                  {countdown && <> · {countdown}</>}
                </p>

                <div className={`status-big ${open ? 'open' : ''}`}>
                  <span className={`dot ${open ? 'live' : ''}`} style={{ width: 11, height: 11 }} />
                  {gym?.status_mode === 'manual'
                    ? (open ? 'الحالة محدّثة من الإدارة' : 'أغلقت الإدارة الصالة مؤقتًا')
                    : (open ? 'حسب التوقيت الأسبوعي' : 'خارج ساعات العمل')}
                </div>

                {gym?.notice && <div className="notice" style={{ marginTop: 18 }}>📣 {gym.notice}</div>}

                <div className="days">
                  {DAYS.map((label, i) => {
                    const d = i + 1;
                    const enabled = (gym?.open_days ?? [1, 2, 3, 4, 5, 6, 7]).includes(d);
                    return (
                      <div key={label} className={`day ${enabled ? 'on' : ''} ${d === todayDow ? 'today' : ''}`}>
                        {label.slice(0, 3)}
                      </div>
                    );
                  })}
                </div>
                <div className="hint">تحديث تلقائي كل 30 ثانية · {gym?.timezone ?? 'Africa/Algiers'}</div>
              </>
            )}
          </section>

          {/* member lookup */}
          <section className="card">
            <h2 style={{ fontSize: '1rem', fontWeight: 800, margin: '0 0 4px' }}>اشتراكي</h2>
            <p className="hint" style={{ marginBottom: 16 }}>
              أدخل رمز العضوية (مثال M-001) وآخر 4 أرقام من رقم هاتفك.
            </p>

            <form onSubmit={lookup} className="grid" style={{ gap: 12 }}>
              <div>
                <label className="label" htmlFor="code">رمز العضوية</label>
                <input id="code" className="input" value={code} onChange={(e) => setCode(e.target.value)}
                  placeholder="M-001" required style={{ direction: 'ltr', textAlign: 'right' }} />
              </div>
              <div>
                <label className="label" htmlFor="phone">آخر 4 أرقام من الهاتف</label>
                <input id="phone" className="input" value={phone} onChange={(e) => setPhone(e.target.value)}
                  placeholder="2233" inputMode="numeric" maxLength={4}
                  style={{ direction: 'ltr', textAlign: 'right', letterSpacing: '.25em' }} />
              </div>
              <button className="btn" type="submit" disabled={busy || !code.trim()}>
                {busy ? 'جارٍ التحقق…' : 'عرض حالة اشتراكي'}
              </button>
            </form>

            {lookupError && (
              <p className="badge bad" style={{ marginTop: 14, display: 'block', textAlign: 'center' }}>{lookupError}</p>
            )}

            {member?.ok && member.member && (
              <div style={{ marginTop: 18, borderTop: '1px solid var(--line)', paddingTop: 18 }}>
                <div style={{ display: 'flex', alignItems: 'center', gap: 14 }}>
                  <Ring
                    value={Math.max(0, member.member.days_left ?? 0)}
                    max={Math.max(30, member.member.days_left ?? 0)}
                    label={member.member.has_subscription ? String(Math.max(0, member.member.days_left ?? 0)) : '—'}
                    sub="يوم متبقٍ"
                  />
                  <div>
                    <div style={{ fontWeight: 800 }}>{member.member.full_name}</div>
                    <div className="hint" style={{ marginTop: 2 }}>
                      {member.member.has_subscription ? member.member.plan_name : 'لا يوجد اشتراك مسجّل'}
                    </div>
                    {member.member.has_subscription && (
                      <>
                        <div className="hint">ينتهي في {member.member.end_date}</div>
                        <div style={{ marginTop: 8 }}>
                          <span className={`badge ${
                            member.member.status === 'active' ? 'good'
                              : member.member.status === 'frozen' ? 'warn'
                              : 'bad'
                          }`}>
                            {member.member.status === 'active' ? fmtDaysLeft(member.member.days_left ?? 0)
                              : member.member.status === 'frozen' ? 'مجمّد مؤقتًا'
                              : 'منتهي — يلزم التجديد'}
                          </span>
                        </div>
                        {(member.member.sessions_total ?? 0) > 0 && (
                          <div className="hint">حصص متبقية: {member.member.sessions_left} / {member.member.sessions_total}</div>
                        )}
                      </>
                    )}
                  </div>
                </div>

                {member.member.status === 'expired' && (
                  <div className="notice" style={{ marginTop: 16 }}>
                    انتهى اشتراكك ✋ جدّد الآن من الاستقبال لمواصلة التمرين.
                    {gym?.phone && <> · <a href={`tel:${gym.phone}`} style={{ color: 'var(--accent)' }}>{gym.phone}</a></>}
                  </div>
                )}
              </div>
            )}
          </section>
        </div>

        {/* announcements */}
        <section className="card" style={{ marginTop: 14 }}>
          <h2 style={{ fontSize: '1rem', fontWeight: 800, margin: '0 0 6px' }}>إعلانات النادي</h2>
          {announcements.length === 0 ? (
            <p className="hint">لا توجد إعلانات حاليًا.</p>
          ) : (
            announcements.map((a) => (
              <article key={a.id} className="announce">
                <h3 className="announce-title">
                  {a.pinned && <span className="badge good">مثبّت</span>}
                  {a.title}
                </h3>
                <p className="announce-body">{a.body}</p>
                <div className="announce-date">{new Date(a.created_at).toLocaleDateString('ar-DZ')}</div>
              </article>
            ))
          )}
        </section>

        <footer className="footer">
          {gym?.address && <div>{gym.address}{gym.city ? ` · ${gym.city}` : ''}</div>}
          {gym?.phone && <div dir="ltr">{gym.phone}</div>}
          <div>مدعوم بـ <a href="https://github.com/userkxm00/gym" target="_blank" rel="noreferrer">GYM OS</a></div>
        </footer>
      </div>
    </main>
  );
}
