import BookingForm from '@/components/BookingForm';
import { fetchClasses, fetchSettings } from '@/lib/data';

export const dynamic = 'force-dynamic';

export default async function BookPage() {
  const [settings, classes] = await Promise.all([fetchSettings(), fetchClasses()]);
  return <BookingForm classes={classes} timeZone={settings.timezone} />;
}
