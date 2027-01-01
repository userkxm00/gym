import type { MetadataRoute } from 'next';

const BASE = process.env.NEXT_PUBLIC_SITE_URL ?? 'https://gymflow.example.com';

export default function sitemap(): MetadataRoute.Sitemap {
  const routes = ['', '/plans', '/trainers', '/schedule', '/announcements', '/check', '/book'];
  return routes.map((r) => ({
    url: `${BASE}${r}`,
    lastModified: new Date(),
    changeFrequency: r === '' ? 'daily' : 'weekly',
    priority: r === '' ? 1 : 0.8,
  }));
}
