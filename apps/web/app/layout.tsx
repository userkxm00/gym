import type { Metadata, Viewport } from 'next';
import './globals.css';

export const metadata: Metadata = {
  title: 'ناديي — الحالة والأشتراكات',
  description: 'تابع حالة النادي، ساعات العمل، والأيام المتبقية في اشتراكك.',
};

export const viewport: Viewport = {
  themeColor: '#070a0f',
  width: 'device-width',
  initialScale: 1,
};

export default function RootLayout({ children }: { children: React.ReactNode }) {
  return (
    <html lang="ar" dir="rtl" data-mode="dark">
      <body>{children}</body>
    </html>
  );
}
