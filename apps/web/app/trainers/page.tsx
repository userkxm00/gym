import TrainersClient from '@/components/TrainersClient';
import { fetchTrainers } from '@/lib/data';

export const dynamic = 'force-dynamic';

export default async function TrainersPage() {
  const trainers = await fetchTrainers();
  return <TrainersClient trainers={trainers} />;
}
