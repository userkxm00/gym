import type { CSSProperties, ReactNode } from 'react';
import type { Metadata } from 'next';
import './globals.css';
import LanguageProvider from '@/components/LanguageProvider';
import ThemeProvider from '@/components/ThemeProvider';
import Header from '@/components/Header';
import Footer from '@/components/Footer';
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
        <LanguageProvider>
          <ThemeProvider>
          <Header gymName={settings.name} logoUrl={settings.logoUrl} />
          <main>{children}</main>
          <Footer settings={settings} />
        </ThemeProvider>
        </LanguageProvider>
      </body>
    </html>
  );
}
