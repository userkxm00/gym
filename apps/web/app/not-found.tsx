'use client';

import Link from 'next/link';
import { useLang } from '@/components/LanguageProvider';
import { AlertIcon, ArrowRightIcon } from '@/components/icons';

export default function NotFound() {
  const { t } = useLang();
  return (
    <div className="container">
      <div className="page-head">
        <h1>
          <span className="page-icon"><AlertIcon size={26} /></span> 404
        </h1>
        <p>—</p>
      </div>
      <div style={{ textAlign: 'center', paddingBottom: 40 }}>
        <Link href="/" className="btn btn-primary">
          {t.navHome} <ArrowRightIcon size={17} />
        </Link>
      </div>
    </div>
  );
}
