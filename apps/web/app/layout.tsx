import type { CSSProperties, ReactNode } from 'react';
import type { Metadata, Viewport } from 'next';
import '@fontsource-variable/inter';
import '@fontsource-variable/manrope';
import './globals.css';
import LanguageProvider from '@/components/LanguageProvider';
import ThemeProvider from '@/components/ThemeProvider';
import Header from '@/components/Header';
import Footer from '@/components/Footer';
import RevealOnScroll from '@/components/RevealOnScroll';
import BackToTop from '@/components/BackToTop';
import GlassLight from '@/components/GlassLight';
import WhatsAppFloat from '@/components/WhatsAppFloat';
import PwaRegister from '@/components/PwaRegister';
import { fetchSettings, whatsappLink } from '@/lib/data';

export const dynamic = 'force-dynamic';

const SITE_URL = process.env.NEXT_PUBLIC_SITE_URL ?? 'https://gymflow.example.com';

export const metadata: Metadata = {
  metadataBase: new URL(SITE_URL),
  alternates: {
    languages: {
      fr: '/fr',
      en: '/en',
      ar: '/ar',
      es: '/es',
      de: '/de',
      'x-default': '/',
    },
  },
  openGraph: {
    title: 'GymFlow — Votre salle de sport',
    description: 'Horaires, formules, coachs et vérification d\'abonnement de votre salle de sport.',
    url: SITE_URL,
    type: 'website',
    images: [{ url: '/icon-512.png', width: 512, height: 512, alt: 'GymFlow' }],
  },
  twitter: {
    card: 'summary_large_image',
    title: 'GymFlow',
    description: 'Horaires, formules, coachs et abonnement.',
  },
  title: 'GymFlow — Votre salle de sport',
  description: 'Horaires, formules, coachs et vérification d\'abonnement de votre salle de sport.',
  icons: {
    icon: '/icon.svg',
    apple: '/apple-touch-icon.png',
  },
};

export const viewport: Viewport = {
  themeColor: '#020617',
};

export default async function RootLayout({ children }: { children: ReactNode }) {
  const settings = await fetchSettings();

  return (
    <html lang="fr">
      <body style={{ '--primary': settings.primaryColor } as CSSProperties}>
        <noscript>
          <style>{`.reveal > * { opacity: 1 !important; animation: none !important; }`}</style>
        </noscript>
        <LanguageProvider>
          <ThemeProvider>
            <Header gymName={settings.name} logoUrl={settings.logoUrl} />
            <main>{children}</main>
            <Footer settings={settings} />
            <RevealOnScroll />
            <BackToTop />
            <WhatsAppFloat href={whatsappLink(settings)} />
            <PwaRegister />
            <script
              type="application/ld+json"
              dangerouslySetInnerHTML={{
                __html: JSON.stringify({
                  '@context': 'https://schema.org',
                  '@type': 'ExerciseGym',
                  name: settings.name,
                  url: SITE_URL,
                  telephone: settings.phone || undefined,
                  address: settings.address || undefined,
                  openingHours: `${settings.opensAt}-${settings.closesAt}`,
                  priceRange: settings.currency,
                  sameAs: [settings.instagram, settings.facebook].filter(Boolean),
                }),
              }}
            />
            <GlassLight />
          </ThemeProvider>
        </LanguageProvider>
      </body>
    </html>
  );
}
