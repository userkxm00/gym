'use client';

import { useLang } from './LanguageProvider';
import { whatsappLink, type GymSettings } from '@/lib/data';
import { PhoneIcon, WhatsAppIcon } from './icons';

export default function SupportClient({ settings }: { settings: GymSettings }) {
  const { t } = useLang();
  const wa = whatsappLink(settings);
  return (
    <main className="container legal-page">
      <h1>{t.supportTitle}</h1>
      <p>{t.supportP1}</p>
      <p>{t.supportP2}</p>
      <p>{t.supportP3}</p>
      <div className="legal-actions">
        {wa !== '#' && (
          <a className="btn btn-primary" href={wa} target="_blank" rel="noreferrer">
            <WhatsAppIcon size={17} /> {t.whatsappUs}
          </a>
        )}
        {settings.phone && (
          <a className="btn btn-primary" href={`tel:${settings.phone.replace(/\s/g, '')}`}>
            <PhoneIcon size={17} /> {t.callUs}
          </a>
        )}
      </div>
    </main>
  );
}
