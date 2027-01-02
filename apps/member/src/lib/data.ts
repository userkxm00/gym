import type { MuscleId, EquipmentId } from './exercises';

export interface SubResult {
  first_name: string;
  status: string;
  days_remaining: number | null;
  end_date: string | null;
  plan_name_en: string | null;
  plan_name_fr: string | null;
  member_code: string | null;
  sessions_left: number | null;
  plan_id: string | null;
  payment_link: string | null;
  visits_30d: number | null;
  last_visit: string | null;
}

export interface BodyLog {
  log_date: string;
  weight_kg: number;
  note: string;
}

export interface WorkoutLog {
  log_date: string;
  exercise: string;
  detail: string;
}

export interface Progress {
  body: BodyLog[];
  workouts: WorkoutLog[];
}

export interface ProgramRow {
  id: string;
  plan_id: string | null;
  title_en: string;
  title_fr: string;
  body_en: string;
  body_fr: string;
}

export interface GymClass {
  id: string;
  titleFr: string;
  titleEn: string;
  trainerName: string;
  dayOfWeek: number; // 0 = Monday
  startTime: string;
  endTime: string;
  capacity: number | null;
  room: string;
}

export function localize(en: string, fr: string, lang: string): string {
  return lang === 'fr' ? fr || en : en || fr;
}

export function initials(name: string): string {
  return name
    .split(/\s+/)
    .filter(Boolean)
    .slice(0, 2)
    .map((w) => w[0]?.toUpperCase() ?? '')
    .join('');
}

export function daysAgoISO(n: number): string {
  const d = new Date();
  d.setDate(d.getDate() - n);
  return d.toISOString().slice(0, 10);
}

/** Date (YYYY-MM-DD) of the next occurrence (today included) of a weekday (Mon=0). */
export function nextClassDateISO(dayOfWeek: number): string {
  const now = new Date();
  const todayMon = (now.getDay() + 6) % 7;
  const diff = (dayOfWeek - todayMon + 7) % 7;
  const d = new Date(now.getFullYear(), now.getMonth(), now.getDate() + diff);
  const pad = (n: number) => String(n).padStart(2, '0');
  return `${d.getFullYear()}-${pad(d.getMonth() + 1)}-${pad(d.getDate())}`;
}

export function fmtTime(t: string): string {
  // 'HH:MM:SS' or 'HH:MM' -> 'HH:MM'
  return t.slice(0, 5);
}

export function parseWeight(detail: string): number {
  const at = detail.match(/@\s*(\d+(?:[.,]\d+)?)/);
  if (at) return parseFloat(at[1].replace(',', '.'));
  const nums = Array.from(detail.matchAll(/\d+(?:[.,]\d+)?/g)).map((m) =>
    parseFloat(m[0].replace(',', '.')),
  );
  return nums.length > 1 ? Math.max(...nums.slice(1)) : 0;
}

// ---------------------------------------------------------------------------
// Demo data (shown when no member is signed in yet / offline preview)
// ---------------------------------------------------------------------------

export interface ProfileData {
  full_name: string;
  phone: string | null;
  email: string | null;
  birth_date: string | null;
  gender: string | null;
  notes: string | null;
  member_code: string | null;
}

export const DEMO_SUB: SubResult = {
  first_name: 'Karim',
  status: 'active',
  days_remaining: 12,
  end_date: daysAgoISO(-12),
  plan_name_en: 'Quarterly',
  plan_name_fr: 'Trimestriel',
  member_code: 'GFDEMO12',
  sessions_left: 18,
  plan_id: null,
  payment_link: '',
  visits_30d: 9,
  last_visit: daysAgoISO(2),
};

export const DEMO_PROFILE: ProfileData = {
  // Email intentionally empty: the demo shows a member completing the
  // data the gym owner had not filled in yet.
  full_name: 'Karim Benali',
  phone: '+213 555 00 11 22',
  email: '',
  birth_date: '1998-05-12',
  gender: 'male',
  notes: '',
  member_code: 'GFDEMO12',
};

export const DEMO_PROGRESS: Progress = {
  body: [
    { log_date: daysAgoISO(2), weight_kg: 80.4, note: '' },
    { log_date: daysAgoISO(9), weight_kg: 81.2, note: '' },
    { log_date: daysAgoISO(23), weight_kg: 82.0, note: '' },
  ],
  workouts: [
    { log_date: daysAgoISO(2), exercise: 'Bench press', detail: '3x10 @ 60 kg' },
    { log_date: daysAgoISO(5), exercise: 'Squat', detail: '3x8 @ 80 kg' },
    { log_date: daysAgoISO(9), exercise: 'Bench press', detail: '3x10 @ 55 kg' },
  ],
};

export const DEMO_PROGRAMS: ProgramRow[] = [
  {
    id: 'demo-p1',
    plan_id: null,
    title_en: 'Full body starter',
    title_fr: 'Full body débutant',
    body_en: 'Warm-up 5 min\nSquats 3x10\nPush-ups 3x8\nRows 3x10\nPlank 3x40s',
    body_fr: 'Échauffement 5 min\nSquats 3x10\nPompes 3x8\nRowing 3x10\nPlanche 3x40s',
  },
  {
    id: 'demo-p2',
    plan_id: null,
    title_en: 'Legs day',
    title_fr: 'Journée jambes',
    body_en: 'Squats 4x8\nLeg press 3x12\nLunges 3x10\nCalf raises 4x15',
    body_fr: 'Squats 4x8\nPresse à cuisses 3x12\nFentes 3x10\nMollets 4x15',
  },
];

export const DEMO_CLASSES: GymClass[] = [
  { id: 'demo-c1', titleFr: 'Cardio du matin', titleEn: 'Morning cardio', trainerName: 'Yacine Cherif', dayOfWeek: 0, startTime: '07:00', endTime: '08:00', capacity: 20, room: 'Salle A' },
  { id: 'demo-c2', titleFr: 'Musculation guidée', titleEn: 'Guided strength', trainerName: 'Sara Mansouri', dayOfWeek: 1, startTime: '18:00', endTime: '19:00', capacity: 15, room: 'Salle B' },
  { id: 'demo-c3', titleFr: 'Yoga doux', titleEn: 'Gentle yoga', trainerName: 'Lina Haddad', dayOfWeek: 2, startTime: '10:00', endTime: '11:00', capacity: 25, room: 'Studio' },
  { id: 'demo-c4', titleFr: 'HIIT explosif', titleEn: 'Explosive HIIT', trainerName: 'Yacine Cherif', dayOfWeek: 3, startTime: '17:30', endTime: '18:30', capacity: 20, room: 'Salle A' },
];

export type { MuscleId, EquipmentId };
