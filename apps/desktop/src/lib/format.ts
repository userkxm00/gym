import type { Theme } from '../types';

export const CURRENCIES: Record<string, string> = {
  DZD: 'دج', MAD: 'درهم', TND: 'د.ت', EGP: 'ج.م', SAR: 'ر.س', AED: 'د.إ',
  QAR: 'ر.ق', KWD: 'د.ك', BHD: 'د.ب', OMR: 'ر.ع', JOD: 'د.أ', LYD: 'د.ل',
  USD: '$', EUR: '€', GBP: '£', TRY: '₺',
};

export function fmtMoney(n: number, currency = 'DZD'): string {
  const sym = CURRENCIES[currency] ?? currency;
  const rounded = Math.round(Number(n) || 0);
  return `${rounded.toLocaleString('en-US')} ${sym}`;
}

export function fmtNum(n: number): string {
  return (Number(n) || 0).toLocaleString('en-US');
}

export function todayISO(): string {
  const d = new Date();
  return `${d.getFullYear()}-${String(d.getMonth() + 1).padStart(2, '0')}-${String(d.getDate()).padStart(2, '0')}`;
}

export function addDaysISO(iso: string, days: number): string {
  const d = new Date(iso + 'T12:00:00');
  d.setDate(d.getDate() + days);
  return `${d.getFullYear()}-${String(d.getMonth() + 1).padStart(2, '0')}-${String(d.getDate()).padStart(2, '0')}`;
}

export function daysBetween(fromISO: string, toISO: string): number {
  const a = new Date(fromISO + 'T00:00:00').getTime();
  const b = new Date(toISO + 'T00:00:00').getTime();
  return Math.round((b - a) / 86_400_000);
}

export function fmtDate(iso: string | null | undefined): string {
  if (!iso) return '—';
  const d = new Date(iso.length <= 10 ? iso + 'T12:00:00' : iso);
  if (isNaN(d.getTime())) return '—';
  return d.toLocaleDateString('ar-DZ', { day: '2-digit', month: 'short', year: 'numeric' });
}

export function fmtTime(iso: string | null | undefined): string {
  if (!iso) return '—';
  const d = new Date(iso);
  if (isNaN(d.getTime())) return '—';
  return d.toLocaleTimeString('ar-DZ', { hour: '2-digit', minute: '2-digit' });
}

export function fmtDateTime(iso: string | null | undefined): string {
  if (!iso) return '—';
  return `${fmtDate(iso)} · ${fmtTime(iso)}`;
}

export function relativeTime(iso: string | null | undefined): string {
  if (!iso) return '—';
  const diff = Date.now() - new Date(iso).getTime();
  const mins = Math.round(diff / 60000);
  if (mins < 1) return 'الآن';
  if (mins < 60) return `قبل ${mins} دقيقة`;
  const hours = Math.round(mins / 60);
  if (hours < 24) return `قبل ${hours} ساعة`;
  const days = Math.round(hours / 24);
  return `قبل ${days} يوم`;
}

export function initials(name: string): string {
  const parts = name.trim().split(/\s+/).slice(0, 2);
  return parts.map((p) => p[0]?.toUpperCase() ?? '').join('');
}

const AVATAR_HUES = [160, 200, 265, 20, 330, 45, 120, 240];
export function avatarHue(seed: string): number {
  let h = 0;
  for (let i = 0; i < seed.length; i++) h = (h * 31 + seed.charCodeAt(i)) % 997;
  return AVATAR_HUES[h % AVATAR_HUES.length];
}

export function slugify(s: string): string {
  const base = s
    .toLowerCase()
    .replace(/[^\p{L}\p{N}]+/gu, '-')
    .replace(/^-+|-+$/g, '')
    .slice(0, 40);
  return base || 'gym';
}

export const PRESETS: { id: string; name: string; accent: string }[] = [
  { id: 'emerald', name: 'زمردي', accent: '#10b981' },
  { id: 'royal', name: 'أزرق ملكي', accent: '#3b82f6' },
  { id: 'violet', name: 'بنفسجي', accent: '#8b5cf6' },
  { id: 'ember', name: 'برتقالي', accent: '#f97316' },
  { id: 'crimson', name: 'أحمر', accent: '#ef4444' },
  { id: 'gold', name: 'ذهبي', accent: '#eab308' },
  { id: 'teal', name: 'فيروزي', accent: '#14b8a6' },
  { id: 'pink', name: 'وردي', accent: '#ec4899' },
];

export const DEFAULT_THEME: Theme = {
  preset: 'emerald', accent: '#10b981', mode: 'dark', radius: 16, font: 'Cairo',
};

/** Applies the theme to <html> so every Tailwind colour token follows. */
export function applyTheme(theme: Theme) {
  const root = document.documentElement;
  root.setAttribute('data-mode', theme.mode);
  root.style.setProperty('--accent', theme.accent);
  root.style.setProperty('--radius', `${theme.radius}px`);
  root.style.setProperty(
    '--accent-ink',
    theme.mode === 'light' ? '#ffffff' : luminanceInk(theme.accent),
  );
  const meta = document.querySelector('meta[name="theme-color"]');
  if (meta) meta.setAttribute('content', theme.mode === 'light' ? '#f4f6fa' : '#070a0f');
}

function luminanceInk(hex: string): string {
  const h = hex.replace('#', '');
  const n = h.length === 3 ? h.split('').map((c) => c + c).join('') : h;
  const r = parseInt(n.slice(0, 2), 16) / 255;
  const g = parseInt(n.slice(2, 4), 16) / 255;
  const b = parseInt(n.slice(4, 6), 16) / 255;
  const lum = 0.2126 * r + 0.7152 * g + 0.0722 * b;
  return lum > 0.55 ? '#04120c' : '#ffffff';
}

/** "مفتوح الآن" / "مغلق الآن" from the gym schedule (same rule as the SQL function). */
export function isOpenNow(gym: {
  statusMode: string; isOpen: boolean; openTime: string; closeTime: string; openDays: number[];
}): boolean {
  if (gym.statusMode === 'manual') return gym.isOpen;
  const now = new Date();
  const dow = ((now.getDay() + 6) % 7) + 1; // Mon=1 … Sun=7
  if (!gym.openDays.includes(dow)) return false;
  const mins = now.getHours() * 60 + now.getMinutes();
  const [oh, om] = gym.openTime.split(':').map(Number);
  const [ch, cm] = gym.closeTime.split(':').map(Number);
  const open = oh * 60 + om;
  const close = ch * 60 + cm;
  return close > open ? mins >= open && mins < close : mins >= open || mins < close;
}
