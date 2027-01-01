'use client';

import { useEffect, useRef, useState, type FormEvent } from 'react';
import Link from 'next/link';
import { useLang } from '@/components/LanguageProvider';
import { getSupabase, supabaseConfigured } from '@/lib/supabase';
import CountUp from '@/components/CountUp';
import { initials, localize } from '@/lib/data';
import { localeFor } from '@/lib/i18n';
import {
  AlertIcon,
  CalendarIcon,
  CheckIcon,
  ShieldIcon,
  SearchIcon,
  SnowflakeIcon,
  SparkleIcon,
  XIcon,
} from '@/components/icons';

interface SubResult {
  first_name: string;
  status: string;
  days_remaining: number | null;
  end_date: string | null;
  plan_name_en: string | null;
  plan_name_fr: string | null;
  member_code: string | null;
  sessions_left: number | null;
  plan_id: string | null;
  payment_link: string | null;
  visits_30d: number | null;
  last_visit: string | null;
}

interface BodyLog {
  log_date: string;
  weight_kg: number;
  note: string;
}

interface WorkoutLog {
  log_date: string;
  exercise: string;
  detail: string;
}

interface Progress {
  body: BodyLog[];
  workouts: WorkoutLog[];
}

function daysAgoISO(n: number): string {
  const d = new Date();
  d.setDate(d.getDate() - n);
  return d.toISOString().slice(0, 10);
}

const DEMO_PROGRESS: Progress = {
  body: [
    { log_date: daysAgoISO(9), weight_kg: 81.2, note: '' },
    { log_date: daysAgoISO(23), weight_kg: 82.0, note: '' },
  ],
  workouts: [
    { log_date: daysAgoISO(2), exercise: 'Bench press', detail: '3x10 @ 60 kg' },
    { log_date: daysAgoISO(5), exercise: 'Squat', detail: '3x8 @ 80 kg' },
    { log_date: daysAgoISO(9), exercise: 'Bench press', detail: '3x10 @ 55 kg' },
  ],
};

interface ProgramRow {
  id: string;
  plan_id: string | null;
  title_en: string;
  title_fr: string;
  body_en: string;
  body_fr: string;
}

const DEMO_PROGRAMS: ProgramRow[] = [
  {
    id: 'demo-1',
    plan_id: null,
    title_en: 'Full body starter (demo)',
    title_fr: 'Full body débutant (démo)',
    body_en: 'Warm-up 5 min\nSquats 3x10\nPush-ups 3x8\nRows 3x10\nPlank 3x40s',
    body_fr: 'Échauffement 5 min\nSquats 3x10\nPompes 3x8\nRowing 3x10\nPlanche 3x40s',
  },
];

function demoResult(): SubResult {
  const end = new Date();
  end.setDate(end.getDate() + 12);
  return {
    first_name: 'Karim',
    status: 'active',
    days_remaining: 12,
    end_date: end.toISOString().slice(0, 10),
    plan_name_en: 'Quarterly',
    plan_name_fr: 'Trimestriel',
    member_code: 'GFDEMO12',
    sessions_left: 18,
    plan_id: null,
    payment_link: '',
    visits_30d: 9,
    last_visit: daysAgoISO(2),
  };
}

export default function CheckPage() {
  const { lang, t } = useLang();
  const [identifier, setIdentifier] = useState('');
  const [loading, setLoading] = useState(false);
  const [result, setResult] = useState<SubResult | null>(null);
  const [notFound, setNotFound] = useState(false);
  const [programs, setPrograms] = useState<ProgramRow[]>([]);
  const [progress, setProgress] = useState<Progress | null>(null);
  const [usedId, setUsedId] = useState('');
  const [weightInput, setWeightInput] = useState('');
  const [exInput, setExInput] = useState('');
  const [detInput, setDetInput] = useState('');
  const [busyLog, setBusyLog] = useState(false);
  const [gymId, setGymId] = useState<string | null>(null);
  const [gymDone, setGymDone] = useState<Record<number, boolean>>({});
  const [rest, setRest] = useState<{ ends: number; dur: number } | null>(null);
  const [, setTick] = useState(0);
  const beepedRef = useRef(false);
  const demo = !supabaseConfigured();

  async function onSubmit(e: FormEvent) {
    e.preventDefault();
    const value = identifier.trim();
    if (!value || loading) return;
    setLoading(true);
    setResult(null);
    setNotFound(false);
    setPrograms([]);
    setProgress(null);
    setUsedId(value);
    setGymId(null);
    setRest(null);
    setGymDone({});
    try {
      const digits = value.replace(/\s/g, '');
      const isDemoTrigger = digits === '0550000000' || value.toLowerCase() === 'demo';
      if (demo || isDemoTrigger) {
        // Simulate a tiny network delay so the UX matches the real RPC.
        await new Promise((r) => setTimeout(r, 450));
        if (isDemoTrigger) {
          setResult(demoResult());
          setPrograms(DEMO_PROGRAMS);
          setProgress(DEMO_PROGRESS);
        } else {
          setNotFound(true);
        }
        return;
      }
      const sb = getSupabase();
      if (!sb) {
        setNotFound(true);
        return;
      }
      const { data, error } = await sb.rpc('check_subscription', { p_identifier: value });
      if (error || !data || (data as SubResult[]).length === 0) {
        setNotFound(true);
        return;
      }
      const found = (data as SubResult[])[0];
      setResult(found);
      try {
        const { data: prog } = await sb.rpc('member_progress', { p_identifier: value });
        if (prog) setProgress(prog as Progress);
      } catch {
        setProgress(null);
      }
      // Member hub: workout programs for this plan (or all plans).
      try {
        const { data: progs } = await sb
          .from('programs')
          .select('id,plan_id,title_en,title_fr,body_en,body_fr')
          .eq('is_active', true)
          .is('deleted_at', null)
          .order('sort_order', { ascending: true });
        const rows = ((progs ?? []) as ProgramRow[]).filter(
          (p) => !p.plan_id || !found.plan_id || p.plan_id === found.plan_id,
        );
        setPrograms(rows);
      } catch {
        setPrograms([]);
      }
    } finally {
      setLoading(false);
    }
  }

  const isDemoId = () => {
    const v = usedId.trim();
    return demo || v.toLowerCase() === 'demo' || v.replace(/\s/g, '') === '0550000000';
  };

  async function reloadProgress() {
    const sb = getSupabase();
    if (!sb) return;
    const { data } = await sb.rpc('member_progress', { p_identifier: usedId });
    if (data) setProgress(data as Progress);
  }

  async function submitBody(e: FormEvent) {
    e.preventDefault();
    const w = parseFloat(weightInput.trim().replace(',', '.'));
    if (!w || w <= 0 || busyLog) return;
    setBusyLog(true);
    try {
      const entry: BodyLog = { log_date: new Date().toISOString().slice(0, 10), weight_kg: w, note: '' };
      if (isDemoId()) {
        setProgress((prev) => (prev ? { ...prev, body: [entry, ...prev.body] } : { body: [entry], workouts: [] }));
        setWeightInput('');
        return;
      }
      const sb = getSupabase();
      if (!sb) return;
      const { data } = await sb.rpc('log_body', { p_identifier: usedId, p_weight: w, p_note: '' });
      if (data === true) {
        setWeightInput('');
        await reloadProgress();
      }
    } finally {
      setBusyLog(false);
    }
  }

  async function submitWorkout(e: FormEvent) {
    e.preventDefault();
    if (!exInput.trim() || busyLog) return;
    setBusyLog(true);
    try {
      const entry: WorkoutLog = {
        log_date: new Date().toISOString().slice(0, 10),
        exercise: exInput.trim(),
        detail: detInput.trim(),
      };
      if (isDemoId()) {
        setProgress((prev) => (prev ? { ...prev, workouts: [entry, ...prev.workouts] } : { body: [], workouts: [entry] }));
        setExInput('');
        setDetInput('');
        return;
      }
      const sb = getSupabase();
      if (!sb) return;
      const { data } = await sb.rpc('log_workout', {
        p_identifier: usedId,
        p_exercise: entry.exercise,
        p_detail: entry.detail,
      });
      if (data === true) {
        setExInput('');
        setDetInput('');
        await reloadProgress();
      }
    } finally {
      setBusyLog(false);
    }
  }

  function beep() {
    try {
      const AC = window.AudioContext || (window as unknown as { webkitAudioContext: typeof AudioContext }).webkitAudioContext;
      const ctx = new AC();
      const o = ctx.createOscillator();
      const g = ctx.createGain();
      o.frequency.value = 880;
      o.connect(g);
      g.connect(ctx.destination);
      const t0 = ctx.currentTime;
      g.gain.setValueAtTime(0.16, t0);
      g.gain.exponentialRampToValueAtTime(0.001, t0 + 0.35);
      o.start(t0);
      o.stop(t0 + 0.4);
    } catch {
      /* audio unavailable */
    }
  }

  useEffect(() => {
    if (!rest) return;
    const iv = setInterval(() => {
      setTick((x) => x + 1);
      if (Date.now() >= rest.ends && !beepedRef.current) {
        beepedRef.current = true;
        beep();
        setRest(null);
      }
    }, 200);
    return () => clearInterval(iv);
  }, [rest]);

  const statusMeta = (s: string) => {
    switch (s) {
      case 'active':
        return { label: t.statusActive, cls: 'active', Icon: CheckIcon, color: '#4ade80' };
      case 'frozen':
        return { label: t.statusFrozen, cls: 'frozen', Icon: SnowflakeIcon, color: '#38bdf8' };
      case 'expired':
        return { label: t.statusExpired, cls: 'expired', Icon: XIcon, color: '#f87171' };
      default:
        return { label: t.statusNone, cls: 'none', Icon: AlertIcon, color: '#fbbf24' };
    }
  };

  const fmtEnd = (iso: string) => {
    try {
      return new Intl.DateTimeFormat(localeFor(lang), { dateStyle: 'long' }).format(new Date(iso + 'T00:00:00'));
    } catch {
      return iso;
    }
  };

  const parseWeight = (detail: string): number => {
    const at = detail.match(/@\s*(\d+(?:[.,]\d+)?)/);
    if (at) return parseFloat(at[1].replace(',', '.'));
    const nums = Array.from(detail.matchAll(/\d+(?:[.,]\d+)?/g)).map((m) => parseFloat(m[0].replace(',', '.')));
    return nums.length > 1 ? Math.max(...nums.slice(1)) : 0;
  };
  const prIdx = (() => {
    const best = new Map<string, number>();
    (progress?.workouts ?? []).forEach((w) => {
      const v = parseWeight(w.detail);
      const k = w.exercise.trim().toLowerCase();
      if (v > 0) best.set(k, Math.max(best.get(k) ?? 0, v));
    });
    const out = new Set<number>();
    const achieved = new Set<string>();
    (progress?.workouts ?? []).forEach((w, i) => {
      const k = w.exercise.trim().toLowerCase();
      const v = parseWeight(w.detail);
      if (v > 0 && v >= (best.get(k) ?? 0) && !achieved.has(k)) {
        out.add(i);
        achieved.add(k);
      }
    });
    return out;
  })();
  const gymProgram = gymId ? programs.find((p) => p.id === gymId) ?? null : null;
  const gymLines = gymProgram
    ? localize(gymProgram.body_en, gymProgram.body_fr, lang).split('\n').map((s) => s.trim()).filter(Boolean)
    : [];
  const gymDoneCount = gymLines.filter((_, i) => gymDone[i]).length;
  const restLeft = rest ? Math.max(0, Math.ceil((rest.ends - Date.now()) / 1000)) : 0;

  const meta = result ? statusMeta(result.status) : null;
  const StatusIcon = meta?.Icon ?? CheckIcon;

  return (
    <div className="container">
      <div className="page-head">
        <h1>
          <span className="page-icon"><SearchIcon size={26} /></span> {t.checkTitle}
        </h1>
        <p>{t.checkSubtitle}</p>
      </div>

      <div className="check-wrap">
        <section className="section" style={{ paddingTop: 0 }}>
          <form className="check-form" onSubmit={onSubmit}>
            <input
              type="text"
              inputMode="tel"
              autoComplete="tel"
              placeholder={t.checkPlaceholder}
              value={identifier}
              onChange={(e) => setIdentifier(e.target.value)}
              aria-label={t.checkTitle}
            />
            <button type="submit" className="btn btn-primary" disabled={loading}>
              <SearchIcon size={18} /> {loading ? t.checking : t.checkButton}
            </button>
          </form>

          {demo && (
            <>
              <p className="demo-hint">
                <SparkleIcon size={17} /> <span>{t.demoHint}</span>
              </p>
              <button
                type="button"
                className="chip demo-chip"
                onClick={() => setIdentifier('0550000000')}
              >
                <SparkleIcon size={14} /> 0550 00 00 00
              </button>
            </>
          )}

          {result && meta && (
            <div className="card result-card" role="status">
              <div className="result-head">
                <span
                  className="avatar"
                  style={{
                    width: 62,
                    height: 62,
                    fontSize: 21,
                    margin: 0,
                    border: `3px solid ${meta.color}`,
                    boxShadow: `0 12px 28px ${meta.color}44, inset 0 1px 0 rgba(255,255,255,.35)`,
                  }}
                >
                  {initials(result.first_name)}
                </span>
                <span className="result-name">{result.first_name}</span>
                <span className={`status-tag ${meta.cls}`}>
                  <StatusIcon size={16} /> {meta.label}
                </span>
              </div>

              {result.days_remaining !== null && result.status !== 'none' && (
                <>
                  <div className="big-days">
                    <CountUp value={Math.max(0, result.days_remaining)} duration={1100} />
                  </div>
                  <div className="big-days-label">{t.daysLeft}</div>
                </>
              )}

              <div className="result-meta">
                {result.end_date && (
                  <span className="chip">
                    <CalendarIcon size={14} /> {t.endsOn} {fmtEnd(result.end_date)}
                  </span>
                )}
                {(result.plan_name_fr || result.plan_name_en) && (
                  <span className="chip">
                    <SparkleIcon size={14} /> {t.yourPlan}:{' '}
                    {localize(result.plan_name_en ?? '', result.plan_name_fr ?? '', lang)}
                  </span>
                )}
                {result.sessions_left !== null && result.sessions_left !== undefined && (
                  <span className="chip">
                    <SparkleIcon size={14} /> {t.sessionsLeft}: {result.sessions_left}
                  </span>
                )}
                {result.member_code && (
                  <span className="chip">
                    <ShieldIcon size={14} /> {result.member_code}
                  </span>
                )}
                {result.visits_30d !== null && result.visits_30d !== undefined && (
                  <span className="chip">
                    <SparkleIcon size={14} /> {t.hubVisits30}: {result.visits_30d}
                  </span>
                )}
                {result.last_visit && (
                  <span className="chip">
                    <CalendarIcon size={14} /> {t.hubLastVisit}: {fmtEnd(result.last_visit)}
                  </span>
                )}
              </div>

              <div className="hub-actions">
                {result.payment_link && (
                  <a className="btn btn-primary" href={result.payment_link} target="_blank" rel="noopener noreferrer">
                    {t.payNow}
                  </a>
                )}
                <Link className="btn" href="/schedule">
                  <CalendarIcon size={16} /> {t.viewSchedule}
                </Link>
              </div>
            </div>
          )}

          {result && (
            <div className="hub-programs">
              <h2>{t.hubTitle}</h2>
              <h3 className="hub-programs-title">{t.yourPrograms}</h3>
              <p className="hub-programs-sub">{t.hubSubtitle}</p>
              <div style={{ marginTop: 12 }}>
                <Link className="btn" href="/exercises">
                  {t.exTitle}
                </Link>
              </div>
              {gymProgram && (
                <article className="card program-card" style={{ marginTop: 18 }}>
                  <h3>
                    <span className="card-icon">
                      <SparkleIcon size={19} />
                    </span>
                    {localize(gymProgram.title_en, gymProgram.title_fr, lang)}
                  </h3>
                  <div style={{ height: 8, borderRadius: 4, background: 'rgba(255,255,255,.15)', margin: '10px 0 14px' }}>
                    <div
                      style={{
                        height: 8,
                        borderRadius: 4,
                        width: `${gymLines.length ? (gymDoneCount / gymLines.length) * 100 : 0}%`,
                        background: 'linear-gradient(90deg, #34d399, #4ade80)',
                        transition: 'width .3s ease',
                      }}
                    />
                  </div>
                  {rest && (
                    <div style={{ textAlign: 'center', marginBottom: 14 }}>
                      <div style={{ fontSize: '2rem', fontWeight: 800, lineHeight: 1 }}>
                        {Math.floor(restLeft / 60)}:{String(restLeft % 60).padStart(2, '0')}
                      </div>
                      <div style={{ color: 'var(--muted)', fontSize: 13 }}>{t.gymRest}</div>
                      <div style={{ height: 6, borderRadius: 3, background: 'rgba(255,255,255,.15)', marginTop: 8 }}>
                        <div
                          style={{
                            height: 6,
                            borderRadius: 3,
                            width: `${(restLeft / rest.dur) * 100}%`,
                            background: '#38bdf8',
                            transition: 'width .2s linear',
                          }}
                        />
                      </div>
                    </div>
                  )}
                  <div style={{ display: 'flex', flexDirection: 'column', gap: 8 }}>
                    {gymLines.map((line, i) => (
                      <div
                        key={i}
                        style={{
                          display: 'flex',
                          alignItems: 'center',
                          gap: 10,
                          flexWrap: 'wrap',
                        }}
                      >
                        <button
                          type="button"
                          className="chip"
                          style={{
                            cursor: 'pointer',
                            fontFamily: 'inherit',
                            fontWeight: 700,
                            minWidth: 38,
                            justifyContent: 'center',
                            background: gymDone[i] ? 'rgba(74,222,128,.35)' : undefined,
                          }}
                          onClick={() => setGymDone((d) => ({ ...d, [i]: !d[i] }))}
                        >
                          {gymDone[i] ? '✓' : '○'}
                        </button>
                        <span
                          style={{
                            flex: 1,
                            minWidth: 160,
                            textDecoration: gymDone[i] ? 'line-through' : 'none',
                            opacity: gymDone[i] ? 0.55 : 1,
                          }}
                        >
                          {line}
                        </span>
                        {[60, 90, 120].map((s) => (
                          <button
                            key={s}
                            type="button"
                            className="chip"
                            style={{ cursor: 'pointer', fontFamily: 'inherit' }}
                            onClick={() => {
                              beepedRef.current = false;
                              setRest({ ends: Date.now() + s * 1000, dur: s });
                            }}
                          >
                            {s}s
                          </button>
                        ))}
                      </div>
                    ))}
                  </div>
                  <button
                    type="button"
                    className="btn btn-primary"
                    style={{ marginTop: 16 }}
                    onClick={() => {
                      setGymId(null);
                      setRest(null);
                    }}
                  >
                    {t.gymFinish}
                  </button>
                </article>
              )}
              {programs.length === 0 ? (
                <p className="demo-hint">{t.noPrograms}</p>
              ) : (
                programs.map((p) => {
                  const title = localize(p.title_en, p.title_fr, lang);
                  const body = localize(p.body_en, p.body_fr, lang);
                  return (
                    <article className="card program-card" key={p.id}>
                      <h3>
                        <span className="card-icon">
                          <SparkleIcon size={19} />
                        </span>
                        {title}
                      </h3>
                      {body && <p className="program-body">{body}</p>}
                      <button
                        type="button"
                        className="btn btn-primary"
                        style={{ marginTop: 12 }}
                        onClick={() => {
                          setGymId(p.id);
                          setGymDone({});
                          setRest(null);
                        }}
                      >
                        {t.hubStartWorkout}
                      </button>
                    </article>
                  );
                })
              )}
            </div>
          )}

          {result && progress && (
            <>
              <article className="card program-card" style={{ marginTop: 26 }}>
                <h3>
                  <span className="card-icon">
                    <SparkleIcon size={19} />
                  </span>
                  {t.hubBodyTitle}
                </h3>
                <form className="check-form" onSubmit={submitBody} style={{ marginTop: 12 }}>
                  <input
                    type="text"
                    inputMode="decimal"
                    placeholder={t.hubWeightLabel}
                    value={weightInput}
                    onChange={(e) => setWeightInput(e.target.value)}
                    aria-label={t.hubWeightLabel}
                  />
                  <button type="submit" className="btn btn-primary" disabled={busyLog}>
                    {t.hubAddWeight}
                  </button>
                </form>
                {progress.body.length === 0 ? (
                  <p className="demo-hint" style={{ marginTop: 10 }}>{t.hubNoBody}</p>
                ) : (
                  <div style={{ marginTop: 10, display: 'flex', flexDirection: 'column', gap: 4 }}>
                    {progress.body.slice(0, 6).map((b, i) => (
                      <span key={i} className="chip" style={{ alignSelf: 'flex-start' }}>
                        {b.log_date} · {Number(b.weight_kg).toFixed(1)} kg
                        {b.note ? ` · ${b.note}` : ''}
                      </span>
                    ))}
                  </div>
                )}
              </article>

              <article className="card program-card" style={{ marginTop: 16 }}>
                <h3>
                  <span className="card-icon">
                    <SparkleIcon size={19} />
                  </span>
                  {t.hubWorkoutTitle}
                </h3>
                <form className="check-form" onSubmit={submitWorkout} style={{ marginTop: 12 }}>
                  <input
                    type="text"
                    placeholder={t.hubExerciseLabel}
                    value={exInput}
                    onChange={(e) => setExInput(e.target.value)}
                    aria-label={t.hubExerciseLabel}
                  />
                  <input
                    type="text"
                    placeholder={t.hubDetailLabel}
                    value={detInput}
                    onChange={(e) => setDetInput(e.target.value)}
                    aria-label={t.hubDetailLabel}
                  />
                  <button type="submit" className="btn btn-primary" disabled={busyLog}>
                    {t.hubLogWorkout}
                  </button>
                </form>
                {progress.workouts.length === 0 ? (
                  <p className="demo-hint" style={{ marginTop: 10 }}>{t.hubNoWorkouts}</p>
                ) : (
                  <div style={{ marginTop: 10, display: 'flex', flexDirection: 'column', gap: 4 }}>
                    {progress.workouts.slice(0, 8).map((w, i) => (
                      <span key={i} className="chip" style={{ alignSelf: 'flex-start' }}>
                        {w.log_date} · {w.exercise}
                        {w.detail ? ` — ${w.detail}` : ''}
                        {prIdx.has(i) ? ` · 🏆 ${t.hubPr}` : ''}
                      </span>
                    ))}
                  </div>
                )}
              </article>
            </>
          )}

          {notFound && (
            <div className="card result-card error-card" role="alert">
              <h3 style={{ justifyContent: 'center' }}>
                <span className="card-icon" style={{ background: 'rgba(248,113,113,.25)', color: '#fecaca' }}>
                  <AlertIcon size={19} />
                </span>
                {t.notFoundTitle}
              </h3>
              <p>{t.notFoundText}</p>
            </div>
          )}

          <p className="demo-hint" style={{ color: 'var(--muted)', justifyContent: 'center', textAlign: 'center' }}>
            <ShieldIcon size={16} /> <span>{t.privacyNote}</span>
          </p>
        </section>
      </div>
    </div>
  );
}
