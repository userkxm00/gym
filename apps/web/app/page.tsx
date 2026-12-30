import HomeClient from '@/components/HomeClient';
import {
  fetchAnnouncements,
  fetchClasses,
  fetchPlans,
  fetchSettings,
  isOpenNow,
} from '@/lib/data';

export const dynamic = 'force-dynamic';

export default async function HomePage() {
  const [settings, plans, announcements, classes] = await Promise.all([
    fetchSettings(),
    fetchPlans(),
    fetchAnnouncements(),
    fetchClasses(),
  ]);

  // Today's classes in the gym timezone (dayOfWeek: 0 = Monday ... 6 = Sunday)
  const dayNames = ['Sun', 'Mon', 'Tue', 'Wed', 'Thu', 'Fri', 'Sat'];
  let todayIndex = 0;
  try {
    const wd = new Intl.DateTimeFormat('en-US', {
      timeZone: settings.timezone,
      weekday: 'short',
    }).format(new Date());
    const js = dayNames.indexOf(wd);
    todayIndex = js === 0 ? 6 : Math.max(0, js - 1);
  } catch {
    todayIndex = 0;
  }
  const todayClasses = classes.filter((c) => c.dayOfWeek === todayIndex).slice(0, 3);

  return (
    <HomeClient
      settings={settings}
      plans={plans}
      announcement={announcements[0] ?? null}
      initialOpen={isOpenNow(settings)}
      todayClasses={todayClasses}
      todayIndex={todayIndex}
    />
  );
}
