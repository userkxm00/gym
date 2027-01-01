'use client';

import Link from 'next/link';
import { useLang } from '@/components/LanguageProvider';

export default function OfflinePage() {
  const { t } = useLang();
  return (
    <div className="legal-page">
      <h1>{t.offlineTitle}</h1>
      <p>{t.offlineText}</p>
      <p style={{ display: 'flex', gap: 12, flexWrap: 'wrap' }}>
        <button type="button" className="btn btn-primary" onClick={() => window.location.reload()}>
          {t.offlineRetry}
        </button>
        <Link className="btn" href="/">
          {t.offlineHome}
        </Link>
      </p>
    </div>
  );
}
