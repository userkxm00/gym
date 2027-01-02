// GymFlow Member app configuration, resolved in this order:
//  1. Build-time env (VITE_SUPABASE_URL / VITE_SUPABASE_ANON_KEY) — injected
//     from GitHub Secrets by the Android CI workflow, never committed.
//  2. Device-local override saved from the in-app Settings screen.
//  3. Empty -> the gate screen offers the demo preview + Settings.
//
// The anon key is public by design (RLS + hub RPCs protect the data), but we
// still keep it out of the source tree so secret scanners stay green and gym
// owners can point their own build at their own Supabase project.

export interface MemberConfig {
  url: string;
  anonKey: string;
  // Optional gym identity carried by the pairing QR (v2), shown on the gate.
  gymName?: string;
  phone?: string;
  whatsapp?: string;
  facebook?: string;
  instagram?: string;
  maps?: string;
}

const DEFAULT_CONFIG: MemberConfig = {
  url: '',
  anonKey: '',
};

const LS_KEY = 'gf_member_cfg_v1';

export function getConfig(): MemberConfig {
  try {
    const raw = localStorage.getItem(LS_KEY);
    if (raw) {
      const parsed = JSON.parse(raw) as Partial<MemberConfig>;
      if (parsed.url && parsed.anonKey) {
        return {
          url: parsed.url,
          anonKey: parsed.anonKey,
          gymName: parsed.gymName,
          phone: parsed.phone,
          whatsapp: parsed.whatsapp,
          facebook: parsed.facebook,
          instagram: parsed.instagram,
          maps: parsed.maps,
        };
      }
    }
  } catch {
    /* storage unavailable */
  }
  const envUrl = import.meta.env.VITE_SUPABASE_URL as string | undefined;
  const envKey = import.meta.env.VITE_SUPABASE_ANON_KEY as string | undefined;
  if (envUrl && envKey) return { url: envUrl, anonKey: envKey };
  return DEFAULT_CONFIG;
}

export function saveConfig(cfg: MemberConfig): void {
  try {
    localStorage.setItem(LS_KEY, JSON.stringify(cfg));
  } catch {
    /* ignore */
  }
}

export function resetConfig(): void {
  try {
    localStorage.removeItem(LS_KEY);
  } catch {
    /* ignore */
  }
}
