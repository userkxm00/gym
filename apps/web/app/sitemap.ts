import type { MetadataRoute } from 'next';

const BASE = process.env.NEXT_PUBLIC_SITE_URL ?? 'https://gymflow.example.com';

export default function sitemap(): MetadataRoute.Sitemap {
  const routes = ['', '/plans', '/trainers', '/schedule', '/announcements', '/check', '/book', '/exercises', '/privacy', '/terms', '/support'];
  const prefixes = ['', '/fr', '/en', '/ar', '/es', '/de'];
  return prefixes.flatMap((pre) =>
    routes.map((r) => ({
      url: `${BASE}${pre}${r}`,
      lastModified: new Date(),
      changeFrequency: (r === '' ? 'daily' : 'weekly') as 'daily' | 'weekly',
      priority: r === '' ? (pre === '' ? 1 : 0.9) : 0.8,
    })),
  );
}
