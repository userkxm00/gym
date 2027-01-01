'use client';

import Link from 'next/link';
import { useLang } from './LanguageProvider';
import { fmtTime, whatsappLink, type GymSettings } from '@/lib/data';
import {
  ClockIcon,
  FacebookIcon,
  InstagramIcon,
  MapPinIcon,
  WhatsAppIcon,
  PhoneIcon,
} from './icons';

export default function Footer({ settings }: { settings: GymSettings }) {
  const { t } = useLang();
  const year = new Date().getFullYear();
  const wa = whatsappLink(settings);

  return (
    <footer className="site-footer">
      <div className="container">
        <div className="footer-giant" aria-hidden="true">
          {settings.name}
        </div>
        <div className="footer-inner">
          <div>
            <h4>{settings.name}</h4>
            <p>{t.footerText}</p>
          </div>

          <div className="footer-col">
            <h4>{t.contactTitle}</h4>
            {settings.phone && (
              <a href={`tel:${settings.phone.replace(/\s/g, '')}`}>
                <PhoneIcon size={17} /> {settings.phone}
              </a>
            )}
            {wa !== '#' && (
              <a href={wa} target="_blank" rel="noreferrer">
                <WhatsAppIcon size={18} /> {t.whatsappUs}
              </a>
            )}
            {settings.address && (
              <a href={settings.googleMapsUrl || undefined} target={settings.googleMapsUrl ? '_blank' : undefined} rel="noreferrer">
                <MapPinIcon size={17} /> {settings.address}
              </a>
            )}
          </div>

          <div className="footer-col">
            <h4>{t.hoursTitle}</h4>
            <p style={{ display: 'flex', gap: 9, alignItems: 'center', margin: 0 }}>
              <ClockIcon size={17} /> {fmtTime(settings.opensAt)} — {fmtTime(settings.closesAt)}
            </p>
            {(settings.instagram || settings.facebook) && (
              <div className="social-row">
                {settings.instagram && (
                  <a className="social-btn" href={settings.instagram} target="_blank" rel="noreferrer" aria-label="Instagram">
                    <InstagramIcon size={18} />
                  </a>
                )}
                {settings.facebook && (
                  <a className="social-btn" href={settings.facebook} target="_blank" rel="noreferrer" aria-label="Facebook">
                    <FacebookIcon size={18} />
                  </a>
                )}
              </div>
            )}
            <Link href="/check">{t.navCheck}</Link>
          </div>
        </div>

        <div className="footer-bottom">
          <span>
            © {year} {settings.name} — {t.rights}
          </span>
          <span><Link href="/privacy">{t.privacyTitle}</Link>{' · '}<Link href="/terms">{t.termsTitle}</Link>{' · '}<Link href="/support">{t.supportTitle}</Link>{' · '}GymFlow</span>
        </div>
      </div>
    </footer>
  );
}
