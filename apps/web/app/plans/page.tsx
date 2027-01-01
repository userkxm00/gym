import PlansClient from '@/components/PlansClient';
import { fetchPlans, fetchSettings } from '@/lib/data';

export const dynamic = 'force-dynamic';

export default async function PlansPage() {
  const [plans, settings] = await Promise.all([fetchPlans(), fetchSettings()]);
  return <PlansClient plans={plans} currency={settings.currency} paymentLink={settings.paymentLink} />;
}
