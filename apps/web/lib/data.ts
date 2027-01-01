import { getSupabase } from './supabase';
import { localeFor, type Lang } from './i18n';

// ---------------------------------------------------------------------------
// Types (mirror supabase/schema.sql)
// ---------------------------------------------------------------------------
export interface GymSettings {
  name: string;
  taglineFr: string;
  taglineEn: string;
  logoUrl: string;
  heroImageUrl: string;
  primaryColor: string;
  currency: string;
  timezone: string;
  opensAt: string;
  closesAt: string;
  isOpen: boolean;
  openMode: 'auto' | 'manual';
  address: string;
  phone: string;
  whatsapp: string;
  instagram: string;
  facebook: string;
  googleMapsUrl: string;
  paymentLink: string;
}

export interface Plan {
  id: string;
  nameFr: string;
  nameEn: string;
  descriptionFr: string;
  descriptionEn: string;
  price: number;
  durationDays: number;
  sessionsCount: number | null;
  paymentLink: string;
}

export interface Trainer {
  id: string;
  fullName: string;
  photoUrl: string;
  specialtiesFr: string;
  specialtiesEn: string;
  bioFr: string;
  bioEn: string;
}

export interface GymClass {
  id: string;
  titleFr: string;
  titleEn: string;
  trainerName: string;
  dayOfWeek: number; // 0 = Monday ... 6 = Sunday
  startTime: string;
  endTime: string;
  capacity: number | null;
  room: string;
}

export interface Announcement {
  id: string;
  titleFr: string;
  titleEn: string;
  bodyFr: string;
  bodyEn: string;
  publishedAt: string | null;
}

// ---------------------------------------------------------------------------
// Demo fallback data (used until Supabase env vars are configured)
// ---------------------------------------------------------------------------
export const DEMO_SETTINGS: GymSettings = {
  name: 'Atlas Fitness Club',
  taglineFr: 'Votre place pour devenir plus fort, chaque jour.',
  taglineEn: 'Your place to become stronger, every day.',
  logoUrl: '',
  heroImageUrl: '',
  primaryColor: '#06b6d4',
  currency: 'DZD',
  timezone: 'Africa/Algiers',
  opensAt: '06:00',
  closesAt: '22:00',
  isOpen: true,
  openMode: 'auto',
  address: '12 Rue des Frères, Alger Centre',
  phone: '+213 550 00 00 00',
  whatsapp: '+213550000000',
  instagram: 'https://instagram.com',
  facebook: 'https://facebook.com',
  googleMapsUrl: 'https://maps.google.com',
    paymentLink: '',
};

export const DEMO_PLANS: Plan[] = [
  { id: 'demo-1', nameFr: 'Mensuel', nameEn: 'Monthly', descriptionFr: 'Parfait pour commencer.', descriptionEn: 'Perfect to get started.', price: 3000, durationDays: 30, sessionsCount: null, paymentLink: '' },
  { id: 'demo-2', nameFr: 'Trimestriel', nameEn: 'Quarterly', descriptionFr: 'Le meilleur rapport qualité-prix.', descriptionEn: 'Best value for money.', price: 7500, durationDays: 90, sessionsCount: null, paymentLink: '' },
  { id: 'demo-3', nameFr: 'Annuel', nameEn: 'Yearly', descriptionFr: 'Un an complet au meilleur prix.', descriptionEn: 'A full year at the best price.', price: 24000, durationDays: 365, sessionsCount: null, paymentLink: '' },
  { id: 'demo-4', nameFr: '10 séances', nameEn: '10 sessions', descriptionFr: 'Idéal pour les emplois du temps chargés.', descriptionEn: 'Ideal for busy schedules.', price: 2500, durationDays: 90, sessionsCount: 10, paymentLink: '' },
];

export const DEMO_TRAINERS: Trainer[] = [
  { id: 'demo-t1', fullName: 'Sara Mansouri', photoUrl: '', specialtiesFr: 'Musculation, perte de poids', specialtiesEn: 'Strength, weight loss', bioFr: 'Coach certifiée, 8 ans d\'expérience.', bioEn: 'Certified coach, 8 years of experience.' },
  { id: 'demo-t2', fullName: 'Yacine Cherif', photoUrl: '', specialtiesFr: 'Cross training, cardio', specialtiesEn: 'Cross training, cardio', bioFr: 'Ancien athlète, spécialiste HIIT.', bioEn: 'Former athlete, HIIT specialist.' },
  { id: 'demo-t3', fullName: 'Lina Haddad', photoUrl: '', specialtiesFr: 'Yoga, mobilité', specialtiesEn: 'Yoga, mobility', bioFr: 'Professeure de yoga et stretching.', bioEn: 'Yoga and stretching instructor.' },
];

export const DEMO_CLASSES: GymClass[] = [
  { id: 'demo-c1', titleFr: 'Cardio du matin', titleEn: 'Morning cardio', trainerName: 'Yacine Cherif', dayOfWeek: 0, startTime: '07:00', endTime: '08:00', capacity: 20, room: 'Salle A' },
  { id: 'demo-c2', titleFr: 'Musculation guidée', titleEn: 'Guided strength', trainerName: 'Sara Mansouri', dayOfWeek: 1, startTime: '18:00', endTime: '19:00', capacity: 15, room: 'Salle B' },
  { id: 'demo-c3', titleFr: 'Yoga doux', titleEn: 'Gentle yoga', trainerName: 'Lina Haddad', dayOfWeek: 2, startTime: '10:00', endTime: '11:00', capacity: 25, room: 'Studio' },
  { id: 'demo-c4', titleFr: 'HIIT explosif', titleEn: 'Explosive HIIT', trainerName: 'Yacine Cherif', dayOfWeek: 3, startTime: '17:30', endTime: '18:30', capacity: 20, room: 'Salle A' },
  { id: 'demo-c5', titleFr: 'Renforcement & core', titleEn: 'Strength & core', trainerName: 'Sara Mansouri', dayOfWeek: 4, startTime: '19:00', endTime: '20:00', capacity: 15, room: 'Salle B' },
  { id: 'demo-c6', titleFr: 'Yoga du week-end', titleEn: 'Weekend yoga', trainerName: 'Lina Haddad', dayOfWeek: 5, startTime: '09:00', endTime: '10:00', capacity: 25, room: 'Studio' },
];

export const DEMO_ANNOUNCEMENTS: Announcement[] = [
  { id: 'demo-a1', titleFr: 'Offre de lancement : -20% sur la formule annuelle', titleEn: 'Launch offer: -20% on the yearly plan', bodyFr: 'Profitez de 20% de réduction sur l\'abonnement annuel jusqu\'à la fin du mois. Offre valable à l\'accueil de la salle.', bodyEn: 'Enjoy 20% off the yearly subscription until the end of the month. Offer available at the gym reception.', publishedAt: new Date().toISOString() },
  { id: 'demo-a2', titleFr: 'Nouvelle salle de cardio ouverte', titleEn: 'New cardio room now open', bodyFr: 'Notre nouvel espace cardio avec vue vous attend tous les jours dès 6h00.', bodyEn: 'Our new cardio area with a view is open every day from 6:00 AM.', publishedAt: new Date().toISOString() },
];

// ---------------------------------------------------------------------------
// Fetchers (Supabase anon read-only, demo fallback)
// ---------------------------------------------------------------------------
function str(v: unknown, fallback = ''): string {
  return typeof v === 'string' ? v : fallback;
}
function num(v: unknown, fallback = 0): number {
  return typeof v === 'number' ? v : fallback;
}

export async function fetchSettings(): Promise<GymSettings> {
  const sb = getSupabase();
  if (!sb) return DEMO_SETTINGS;
  const { data } = await sb.from('gym_settings').select('*').eq('id', 1).maybeSingle();
  if (!data) return DEMO_SETTINGS;
  const r = data as Record<string, unknown>;
  return {
    name: str(r.name, DEMO_SETTINGS.name),
    taglineFr: str(r.tagline_fr),
    taglineEn: str(r.tagline_en),
    logoUrl: str(r.logo_url),
    heroImageUrl: str(r.hero_image_url),
    primaryColor: str(r.primary_color, DEMO_SETTINGS.primaryColor) || DEMO_SETTINGS.primaryColor,
    currency: str(r.currency, 'DZD') || 'DZD',
    timezone: str(r.timezone, 'Africa/Algiers') || 'Africa/Algiers',
    opensAt: str(r.opens_at, '06:00'),
    closesAt: str(r.closes_at, '22:00'),
    isOpen: r.is_open === true,
    openMode: r.open_mode === 'manual' ? 'manual' : 'auto',
    address: str(r.address),
    phone: str(r.phone),
    whatsapp: str(r.whatsapp),
    instagram: str(r.instagram),
    facebook: str(r.facebook),
    googleMapsUrl: str(r.google_maps_url),
    paymentLink: str(r.payment_link),
  };
}

export async function fetchPlans(): Promise<Plan[]> {
  const sb = getSupabase();
  if (!sb) return DEMO_PLANS;
  const { data } = await sb
    .from('plans')
    .select('*')
    .eq('is_active', true)
    .is('deleted_at', null)
    .order('sort_order', { ascending: true });
  if (!data || data.length === 0) return DEMO_PLANS;
  return (data as Record<string, unknown>[]).map((r) => ({
    id: str(r.id),
    nameFr: str(r.name_fr),
    nameEn: str(r.name_en),
    descriptionFr: str(r.description_fr),
    descriptionEn: str(r.description_en),
    price: num(r.price),
    durationDays: num(r.duration_days, 30),
    sessionsCount: typeof r.sessions_count === 'number' ? r.sessions_count : null,
    paymentLink: str(r.payment_link),
  }));
}

export async function fetchTrainers(): Promise<Trainer[]> {
  const sb = getSupabase();
  if (!sb) return DEMO_TRAINERS;
  const { data } = await sb
    .from('trainers')
    .select('*')
    .eq('is_active', true)
    .is('deleted_at', null)
    .order('sort_order', { ascending: true });
  if (!data || data.length === 0) return DEMO_TRAINERS;
  return (data as Record<string, unknown>[]).map((r) => ({
    id: str(r.id),
    fullName: str(r.full_name),
    photoUrl: str(r.photo_url),
    specialtiesFr: str(r.specialties_fr),
    specialtiesEn: str(r.specialties_en),
    bioFr: str(r.bio_fr),
    bioEn: str(r.bio_en),
  }));
}

export async function fetchClasses(): Promise<GymClass[]> {
  const sb = getSupabase();
  if (!sb) return DEMO_CLASSES;
  const { data } = await sb
    .from('classes')
    .select('*, trainers(full_name)')
    .eq('is_active', true)
    .is('deleted_at', null)
    .order('day_of_week', { ascending: true })
    .order('start_time', { ascending: true });
  if (!data || data.length === 0) return DEMO_CLASSES;
  return (data as Record<string, unknown>[]).map((r) => {
    const trainer = r.trainers as { full_name?: string } | null;
    return {
      id: str(r.id),
      titleFr: str(r.title_fr),
      titleEn: str(r.title_en),
      trainerName: trainer?.full_name ?? '',
      dayOfWeek: num(r.day_of_week),
      startTime: str(r.start_time),
      endTime: str(r.end_time),
      capacity: typeof r.capacity === 'number' ? r.capacity : null,
      room: str(r.room),
    };
  });
}

export async function fetchAnnouncements(): Promise<Announcement[]> {
  const sb = getSupabase();
  if (!sb) return DEMO_ANNOUNCEMENTS;
  const { data } = await sb
    .from('announcements')
    .select('*')
    .eq('is_published', true)
    .is('deleted_at', null)
    .order('published_at', { ascending: false, nullsFirst: false });
  if (!data || data.length === 0) return DEMO_ANNOUNCEMENTS;
  return (data as Record<string, unknown>[]).map((r) => ({
    id: str(r.id),
    titleFr: str(r.title_fr),
    titleEn: str(r.title_en),
    bodyFr: str(r.body_fr),
    bodyEn: str(r.body_en),
    publishedAt: typeof r.published_at === 'string' ? r.published_at : null,
  }));
}

// ---------------------------------------------------------------------------
// Formatting / status helpers
// ---------------------------------------------------------------------------
export function localize(en: string, fr: string, lang: Lang): string {
  return lang === 'fr' ? fr || en : en || fr;
}

export function fmtMoney(amount: number, currency: string, lang: Lang): string {
  try {
    return new Intl.NumberFormat(localeFor(lang), {
      style: 'currency',
      currency: currency || 'DZD',
      maximumFractionDigits: 0,
    }).format(amount);
  } catch {
    return `${amount} ${currency}`;
  }
}

export function fmtTime(t: string): string {
  return (t ?? '').slice(0, 5);
}

/** Current HH:MM in the gym timezone. */
export function timeInZone(timezone: string): string {
  try {
    return new Intl.DateTimeFormat('en-GB', {
      timeZone: timezone || 'Africa/Algiers',
      hour: '2-digit',
      minute: '2-digit',
      hour12: false,
    }).format(new Date());
  } catch {
    const now = new Date();
    return `${String(now.getHours()).padStart(2, '0')}:${String(now.getMinutes()).padStart(2, '0')}`;
  }
}

export function computeOpen(s: Pick<GymSettings, 'openMode' | 'isOpen' | 'opensAt' | 'closesAt' | 'timezone'>, nowHHMM?: string): boolean {
  if (s.openMode === 'manual') return s.isOpen;
  const t = nowHHMM ?? timeInZone(s.timezone);
  const open = fmtTime(s.opensAt);
  const close = fmtTime(s.closesAt);
  if (open <= close) return t >= open && t < close;
  return t >= open || t < close; // overnight hours
}

export function isOpenNow(s: GymSettings): boolean {
  return computeOpen(s);
}

/** Weekday name for dayOfWeek (0 = Monday ... 6 = Sunday). 2024-01-01 was a Monday. */
export function weekdayName(dayOfWeek: number, lang: Lang): string {
  const d = new Date(Date.UTC(2024, 0, 1 + dayOfWeek));
  return new Intl.DateTimeFormat(localeFor(lang), { weekday: 'long', timeZone: 'UTC' }).format(d);
}

export function initials(name: string): string {
  return name
    .split(/\s+/)
    .filter(Boolean)
    .slice(0, 2)
    .map((w) => w[0]?.toUpperCase() ?? '')
    .join('');
}

export function whatsappLink(settings: GymSettings): string {
  const raw = (settings.whatsapp || settings.phone || '').replace(/[^\d+]/g, '');
  const digits = raw.replace('+', '');
  return digits ? `https://wa.me/${digits}` : '#';
}

// ---------------------------------------------------------------------------
// Bookings (trial requests & class reservations from the public website)
// ---------------------------------------------------------------------------
export interface BookingInput {
  kind: 'trial' | 'class';
  name: string;
  phone: string;
  email?: string;
  message?: string;
  classTitle?: string;
  bookingDate?: string; // YYYY-MM-DD
}

export async function createBooking(input: BookingInput): Promise<boolean> {
  const sb = getSupabase();
  if (!sb) return true; // demo mode: accept silently
  const now = new Date().toISOString();
  const { error } = await sb.from('trial_bookings').insert({
    id: crypto.randomUUID(),
    kind: input.kind,
    name: input.name,
    phone: input.phone,
    email: input.email ?? '',
    message: input.message ?? '',
    class_title: input.classTitle ?? '',
    booking_date: input.kind === 'class' && input.bookingDate ? input.bookingDate : null,
    status: 'new',
    created_at: now,
    updated_at: now,
  });
  return !error;
}

function gymTodayParts(timeZone: string): { y: number; m: number; d: number; weekday: number } {
  // weekday convention: 0 = Monday ... 6 = Sunday
  try {
    const parts = new Intl.DateTimeFormat('en-CA', {
      timeZone, year: 'numeric', month: '2-digit', day: '2-digit', weekday: 'short',
    }).formatToParts(new Date());
    const get = (type: string) => parts.find((p) => p.type === type)?.value ?? '';
    const names = ['Sun', 'Mon', 'Tue', 'Wed', 'Thu', 'Fri', 'Sat'];
    const js = names.indexOf(get('weekday'));
    return {
      y: Number(get('year')), m: Number(get('month')), d: Number(get('day')),
      weekday: js === 0 ? 6 : Math.max(0, js - 1),
    };
  } catch {
    const n = new Date();
    return { y: n.getFullYear(), m: n.getMonth() + 1, d: n.getDate(), weekday: (n.getDay() + 6) % 7 };
  }
}

/** YYYY-MM-DD of the next occurrence (today included) of a weekday, in the gym timezone. */
export function nextClassDate(dayOfWeek: number, timeZone: string): string {
  const { y, m, d, weekday } = gymTodayParts(timeZone);
  const diff = (dayOfWeek - weekday + 7) % 7;
  return new Date(Date.UTC(y, m - 1, d + diff)).toISOString().slice(0, 10);
}

/** Booked-place counts for each class's next session (via RPC; {} in demo mode). */
export async function fetchBookedCounts(
  classes: GymClass[],
  timeZone: string,
): Promise<Record<string, number>> {
  const sb = getSupabase();
  const out: Record<string, number> = {};
  if (!sb) return out;
  await Promise.all(
    classes.map(async (c) => {
      if (c.capacity == null || c.capacity <= 0) return;
      const date = nextClassDate(c.dayOfWeek, timeZone);
      const titles = Array.from(new Set([c.titleFr, c.titleEn].filter(Boolean)));
      let total = 0;
      for (const title of titles) {
        const { data } = await sb.rpc('class_booked_count', {
          p_class_title: title,
          p_booking_date: date,
        });
        if (typeof data === 'number') total += data;
      }
      out[c.id] = total;
    }),
  );
  return out;
}
