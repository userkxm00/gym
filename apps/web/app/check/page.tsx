'use client';

import { useState, type FormEvent } from 'react';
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
}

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
  };
}

export default function CheckPage() {
  const { lang, t } = useLang();
  const [identifier, setIdentifier] = useState('');
  const [loading, setLoading] = useState(false);
  const [result, setResult] = useState<SubResult | null>(null);
  const [notFound, setNotFound] = useState(false);
  const [programs, setPrograms] = useState<ProgramRow[]>([]);
  const demo = !supabaseConfigured();

  async function onSubmit(e: FormEvent) {
    e.preventDefault();
    const value = identifier.trim();
    if (!value || loading) return;
    setLoading(true);
    setResult(null);
    setNotFound(false);
    setPrograms([]);
    try {
      const digits = value.replace(/\s/g, '');
      const isDemoTrigger = digits === '0550000000' || value.toLowerCase() === 'demo';
      if (demo || isDemoTrigger) {
        // Simulate a tiny network delay so the UX matches the real RPC.
        await new Promise((r) => setTimeout(r, 450));
        if (isDemoTrigger) {
          setResult(demoResult());
          setPrograms(DEMO_PROGRAMS);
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
                    </article>
                  );
                })
              )}
            </div>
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
