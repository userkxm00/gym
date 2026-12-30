import HomeClient from '@/components/HomeClient';
import { fetchAnnouncements, fetchPlans, fetchSettings, isOpenNow } from '@/lib/data';

export const dynamic = 'force-dynamic';

export default async function HomePage() {
  const [settings, plans, announcements] = await Promise.all([
    fetchSettings(),
    fetchPlans(),
    fetchAnnouncements(),
  ]);

  return (
    <HomeClient
      settings={settings}
      plans={plans}
      announcement={announcements[0] ?? null}
      initialOpen={isOpenNow(settings)}
    />
  );
}
