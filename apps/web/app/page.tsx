import Portal from './Portal';
import { GYM_SLUG, isConfigured } from '@/lib/supabase';

export const dynamic = 'force-dynamic';

export default function Page() {
  return <Portal defaultSlug={GYM_SLUG} configured={isConfigured} />;
}
