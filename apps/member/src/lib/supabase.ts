import { createClient, type SupabaseClient } from '@supabase/supabase-js';
import type { MemberConfig } from './config';

let cached: { key: string; client: SupabaseClient } | null = null;

export function getSupabase(cfg: MemberConfig): SupabaseClient | null {
  const url = cfg.url.trim().replace(/\/$/, '');
  const key = cfg.anonKey.trim();
  if (!url || !key) return null;
  const cacheKey = `${url}|${key}`;
  if (!cached || cached.key !== cacheKey) {
    cached = { key: cacheKey, client: createClient(url, key) };
  }
  return cached.client;
}
