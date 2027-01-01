'use client';

import { useLang } from '@/components/LanguageProvider';

export default function TermsPage() {
  const { t } = useLang();
  const paras = [t.termsP1, t.termsP2, t.termsP3, t.termsP4, t.termsP5, t.termsP6];
  return (
    <main className="container legal-page">
      <h1>{t.termsTitle}</h1>
      {paras.map((p, i) => (
        <p key={i}>{p}</p>
      ))}
    </main>
  );
}
