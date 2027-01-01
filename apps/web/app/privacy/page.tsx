'use client';

import { useLang } from '@/components/LanguageProvider';

export default function PrivacyPage() {
  const { t } = useLang();
  const paras = [t.privacyP1, t.privacyP2, t.privacyP3, t.privacyP4, t.privacyP5, t.privacyP6];
  return (
    <main className="container legal-page">
      <h1>{t.privacyTitle}</h1>
      {paras.map((p, i) => (
        <p key={i}>{p}</p>
      ))}
    </main>
  );
}
