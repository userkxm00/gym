'use client';

import { useMemo, useState } from 'react';
import { useLang } from '@/components/LanguageProvider';
import { DumbbellIcon, SearchIcon, SparkleIcon } from '@/components/icons';
import { localize } from '@/lib/data';
import { EQUIPMENT, EXERCISES, MUSCLES, type MuscleId } from '@/lib/exercises';

export default function ExercisesPage() {
  const { lang, t } = useLang();
  const [query, setQuery] = useState('');
  const [muscle, setMuscle] = useState<MuscleId | 'all'>('all');

  const visible = useMemo(() => {
    const q = query.trim().toLowerCase();
    return EXERCISES.filter((e) => {
      if (muscle !== 'all' && e.muscle !== muscle) return false;
      if (!q) return true;
      return (
        e.nameFr.toLowerCase().includes(q) ||
        e.nameEn.toLowerCase().includes(q) ||
        MUSCLES[e.muscle][lang].toLowerCase().includes(q)
      );
    });
  }, [query, muscle, lang]);

  const muscleIds = Object.keys(MUSCLES) as MuscleId[];

  return (
    <div className="container">
      <div className="page-head">
        <h1>
          <span className="page-icon">
            <DumbbellIcon size={26} />
          </span>{' '}
          {t.exTitle}
        </h1>
        <p>{t.exSubtitle}</p>
      </div>

      <form
        className="check-form"
        onSubmit={(e) => e.preventDefault()}
        style={{ maxWidth: 640, margin: '0 auto' }}
      >
        <input
          type="text"
          placeholder={t.exSearch}
          value={query}
          onChange={(e) => setQuery(e.target.value)}
          aria-label={t.exSearch}
        />
        <button type="submit" className="btn btn-primary">
          <SearchIcon size={18} /> {t.checkButton}
        </button>
      </form>

      <div style={{ display: 'flex', gap: 8, flexWrap: 'wrap', justifyContent: 'center', marginTop: 18 }}>
        <button
          type="button"
          className="chip"
          style={{
            cursor: 'pointer',
            fontFamily: 'inherit',
            fontWeight: muscle === 'all' ? 700 : 400,
            background: muscle === 'all' ? 'rgba(255,255,255,.22)' : undefined,
          }}
          onClick={() => setMuscle('all')}
        >
          {t.exAllMuscles}
        </button>
        {muscleIds.map((m) => (
          <button
            key={m}
            type="button"
            className="chip"
            style={{
              cursor: 'pointer',
              fontFamily: 'inherit',
              fontWeight: muscle === m ? 700 : 400,
              background: muscle === m ? 'rgba(255,255,255,.22)' : undefined,
            }}
            onClick={() => setMuscle(m)}
          >
            {MUSCLES[m][lang]}
          </button>
        ))}
      </div>

      <div
        style={{
          display: 'grid',
          gridTemplateColumns: 'repeat(auto-fill, minmax(230px, 1fr))',
          gap: 16,
          marginTop: 28,
        }}
      >
        {visible.map((e) => (
          <article className="card" key={e.nameEn + e.muscle}>
            <h3>
              <span className="card-icon">
                <SparkleIcon size={19} />
              </span>
              {localize(e.nameEn, e.nameFr, lang)}
            </h3>
            <div className="result-meta" style={{ justifyContent: 'flex-start' }}>
              <span className="chip">{MUSCLES[e.muscle][lang]}</span>
              <span className="chip">{EQUIPMENT[e.equipment][lang]}</span>
            </div>
          </article>
        ))}
      </div>
    </div>
  );
}
