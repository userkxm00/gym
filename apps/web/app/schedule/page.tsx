import ScheduleClient from '@/components/ScheduleClient';
import { fetchClasses } from '@/lib/data';

export const dynamic = 'force-dynamic';

export default async function SchedulePage() {
  const classes = await fetchClasses();
  return <ScheduleClient classes={classes} />;
}
