import ScheduleClient from '@/components/ScheduleClient';
import { fetchBookedCounts, fetchClasses, fetchSettings } from '@/lib/data';

export const dynamic = 'force-dynamic';

export default async function SchedulePage() {
  const [classes, settings] = await Promise.all([fetchClasses(), fetchSettings()]);
  const bookedCounts = await fetchBookedCounts(classes, settings.timezone);
  return <ScheduleClient classes={classes} bookedCounts={bookedCounts} />;
}
