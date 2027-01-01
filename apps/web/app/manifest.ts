import type { MetadataRoute } from 'next';
import { fetchSettings } from '@/lib/data';

export default async function manifest(): Promise<MetadataRoute.Manifest> {
  const s = await fetchSettings();
  const name = s.name || 'GymFlow';
  const shortName = name.split(' ').slice(0, 2).join(' ').slice(0, 24) || 'GymFlow';
  return {
    name,
    short_name: shortName,
    description: s.taglineFr || s.taglineEn || name,
    start_url: '/',
    display: 'standalone',
    background_color: '#020617',
    theme_color: '#020617',
    icons: [
      { src: '/icon-192.png', sizes: '192x192', type: 'image/png' },
      { src: '/icon-512.png', sizes: '512x512', type: 'image/png' },
      { src: '/icon-512.png', sizes: '512x512', type: 'image/png', purpose: 'maskable' },
    ],
  };
}
