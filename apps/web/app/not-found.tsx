'use client';

import Link from 'next/link';
import { useLang } from '@/components/LanguageProvider';
import { ArrowRightIcon } from '@/components/icons';

export default function NotFound() {
  const { lang, t } = useLang();
  return (
    <div className="container notfound">
      <div className="notfound-num" aria-hidden="true">
        404
      </div>
      <h1 style={{ fontSize: 30, letterSpacing: '-0.02em', margin: '18px 0 10px' }}>
        {lang === 'fr' ? 'Page introuvable' : lang === 'en' ? 'Page not found' : lang === 'es' ? 'Página no encontrada' : lang === 'de' ? 'Seite nicht gefunden' : 'الصفحة غير موجودة'}
      </h1>
      <p style={{ color: 'var(--muted)', maxWidth: 460, margin: '0 auto 28px', lineHeight: 1.65 }}>
        {lang === 'fr'
          ? 'Oups — cette page n\'existe pas ou a été déplacée. Revenez à l\'accueil pour continuer.'
          : lang === 'en'
            ? 'Oops — this page doesn\'t exist or was moved. Head back home to continue.'
            : lang === 'es'
            ? 'Vaya, esta página no existe o se movió. Vuelve al inicio para continuar.'
            : lang === 'de'
            ? 'Oops — diese Seite existiert nicht oder wurde verschoben. Gehen Sie zur Startseite zurück.'
            : 'عذرًا — هذه الصفحة غير موجودة أو تم نقلها. عد إلى الرئيسية للمتابعة.'}
      </p>
      <Link href="/" className="btn btn-primary">
        {t.navHome} <ArrowRightIcon size={17} />
      </Link>
    </div>
  );
}
