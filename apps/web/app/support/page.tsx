import { fetchSettings } from '@/lib/data';
import SupportClient from '@/components/SupportClient';

export default async function SupportPage() {
  const settings = await fetchSettings();
  return <SupportClient settings={settings} />;
}
