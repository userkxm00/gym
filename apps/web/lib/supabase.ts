import { createClient } from '@supabase/supabase-js';

const url = process.env.NEXT_PUBLIC_SUPABASE_URL ?? '';
const anon = process.env.NEXT_PUBLIC_SUPABASE_ANON_KEY ?? '';

export const isConfigured = url.startsWith('http') && anon.length > 20;

export const supabase = createClient(url || 'https://placeholder.supabase.co', anon || 'placeholder', {
  auth: { persistSession: false },
});

export const GYM_SLUG = (process.env.NEXT_PUBLIC_GYM_SLUG ?? 'atlas-gym').trim().toLowerCase();

export interface GymPublic {
  ok: boolean;
  id?: string;
  name?: string;
  slug?: string;
  logo_url?: string | null;
  phone?: string | null;
  address?: string | null;
  city?: string | null;
  timezone?: string;
  currency?: string;
  open_time?: string;
  close_time?: string;
  open_days?: number[];
  is_open?: boolean;
  status_mode?: string;
  notice?: string | null;
  theme?: { preset?: string; accent?: string; mode?: 'dark' | 'light'; radius?: number };
  server_time?: string;
  updated_at?: string;
  error?: string;
}

export interface MemberStatus {
  ok: boolean;
  error?: 'gym_not_found' | 'member_not_found' | 'phone_mismatch';
  member?: {
    full_name: string;
    code: string;
    photo_url?: string | null;
    has_subscription: boolean;
    plan_name?: string;
    start_date?: string;
    end_date?: string;
    days_left?: number;
    status?: 'active' | 'expired' | 'frozen' | 'none';
    sessions_left?: number;
    sessions_total?: number;
  };
}

export interface Announcement {
  id: string;
  title: string;
  body: string;
  pinned: boolean;
  created_at: string;
}

export async function fetchGym(slug: string): Promise<GymPublic> {
  const { data, error } = await supabase.rpc('portal_gym', { p_slug: slug });
  if (error) return { ok: false, error: error.message };
  return data as GymPublic;
}

export async function fetchMember(slug: string, code: string, phoneTail: string): Promise<MemberStatus> {
  const { data, error } = await supabase.rpc('portal_member_status', {
    p_slug: slug,
    p_code: code,
    p_phone_tail: phoneTail,
  });
  if (error) return { ok: false, error: 'member_not_found' };
  return data as MemberStatus;
}

export async function fetchAnnouncements(slug: string): Promise<Announcement[]> {
  const { data, error } = await supabase.rpc('portal_announcements', { p_slug: slug });
  if (error || !data) return [];
  return data as Announcement[];
}
