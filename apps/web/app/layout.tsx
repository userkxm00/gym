import type { CSSProperties, ReactNode } from 'react';
import type { Metadata } from 'next';
import '@fontsource-variable/inter';
import '@fontsource-variable/manrope';
import '@fontsource-variable/newsreader';
import '@fontsource-variable/newsreader/wght-italic.css';
import './globals.css';
import LanguageProvider from '@/components/LanguageProvider';
import ThemeProvider from '@/components/ThemeProvider';
import Header from '@/components/Header';
import Footer from '@/components/Footer';
import RevealOnScroll from '@/components/RevealOnScroll';
import BackToTop from '@/components/BackToTop';
import { fetchSettings } from '@/lib/data';

export const dynamic = 'force-dynamic';

export const metadata: Metadata = {
  title: 'GymFlow — Votre salle de sport',
  description: 'Horaires, formules, coachs et vérification d\'abonnement de votre salle de sport.',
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
          </ThemeProvider>
        </LanguageProvider>
      </body>
    </html>
  );
}
