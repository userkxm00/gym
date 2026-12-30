import NewsClient from '@/components/NewsClient';
import { fetchAnnouncements } from '@/lib/data';

export const dynamic = 'force-dynamic';

export default async function AnnouncementsPage() {
  const announcements = await fetchAnnouncements();
  return <NewsClient announcements={announcements} />;
}
