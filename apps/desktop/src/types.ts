/* Shared domain types — they mirror the SQLite tables (src-tauri/src/db.rs)
   and the Postgres tables (sql/01_schema.sql) 1:1, so sync is a plain copy. */

export type ThemeMode = 'dark' | 'light';

export interface Theme {
  preset: string;
  accent: string;
  mode: ThemeMode;
  radius: number;
  font: string;
}

export interface Gym {
  id: string;
  name: string;
  slug: string;
  logoUrl: string | null;
  phone: string | null;
  address: string | null;
  city: string | null;
  country: string;
  timezone: string;
  currency: string;
  openTime: string;   // "06:00"
  closeTime: string;  // "23:00"
  statusMode: 'auto' | 'manual';
  isOpen: boolean;
  openDays: number[]; // 1..7 (Mon..Sun)
  notice: string | null;
  theme: Theme;
  portalEnabled: boolean;
}

export type MemberStatus = 'active' | 'paused' | 'archived';

export interface Member {
  id: string;
  code: string;
  fullName: string;
  phone: string | null;
  email: string | null;
  gender: 'male' | 'female' | 'other' | null;
  birthDate: string | null;
  photoUrl: string | null;
  goal: string | null;
  notes: string | null;
  status: MemberStatus;
  createdAt: string;
}

export interface Plan {
  id: string;
  name: string;
  kind: 'time' | 'sessions';
  durationDays: number;
  sessions: number;
  price: number;
  description: string | null;
  color: string;
  active: boolean;
  sort: number;
}

export type SubStatus = 'active' | 'expired' | 'frozen' | 'cancelled';

export interface Subscription {
  id: string;
  memberId: string;
  planId: string | null;
  planName: string;
  startDate: string; // yyyy-mm-dd
  endDate: string;
  sessionsTotal: number;
  sessionsLeft: number;
  price: number;
  discount: number;
  paidAmount: number;
  status: SubStatus;
  notes: string | null;
  memberName?: string;
}

export type PayMethod = 'cash' | 'card' | 'transfer' | 'other';

export interface Payment {
  id: string;
  memberId: string | null;
  subscriptionId: string | null;
  amount: number;
  method: PayMethod;
  note: string | null;
  paidAt: string; // ISO
  createdBy: string | null;
  memberName?: string;
}

export interface Checkin {
  id: string;
  memberId: string;
  at: string;
  source: 'manual' | 'qr' | 'kiosk';
  memberName?: string;
}

export interface Expense {
  id: string;
  title: string;
  category: string;
  amount: number;
  spentAt: string;
  note: string | null;
}

export interface Announcement {
  id: string;
  title: string;
  body: string;
  pinned: boolean;
  published: boolean;
  createdAt: string;
}

export type StaffRole = 'owner' | 'manager' | 'trainer' | 'receptionist';

export interface Staff {
  id: string;
  fullName: string;
  email: string | null;
  phone: string | null;
  role: StaffRole;
  active: boolean;
}

export interface Session {
  userId: string;
  email: string;
  fullName: string;
  role: StaffRole;
  gymId: string;
}

export interface Bootstrap {
  firstRun: boolean;
  session: Session | null;
  gym: Gym | null;
}

export interface MemberProfile {
  member: Member;
  subscription: Subscription | null;
  history: Subscription[];
  payments: Payment[];
  checkins: Checkin[];
}

export interface SeriesPoint { label: string; value: number }

export interface Stats {
  totalMembers: number;
  activeMembers: number;
  expiring7: number;
  expired: number;
  todayCheckins: number;
  monthRevenue: number;
  dayRevenue: number;
  monthExpenses: number;
  revenueSeries: SeriesPoint[];
  attendanceSeries: SeriesPoint[];
  expiringList: { memberId: string; memberName: string; phone: string | null; endDate: string; daysLeft: number }[];
  recentPayments: Payment[];
  planMix: { name: string; count: number; color: string }[];
}

export type CloudState =
  | 'offline'   // never configured
  | 'linked'    // configured + signed in
  | 'error';

export interface CloudConfig {
  url: string | null;
  anonKey: string | null;
  projectRef: string | null;
  email: string | null;
  state: CloudState;
  lastSyncAt: string | null;
  lastError: string | null;
  lastPullAt: string | null;
}

export interface CheckinResult {
  ok: boolean;
  member?: Member;
  subscription?: Subscription | null;
  reason?: 'not_found' | 'expired' | 'frozen' | 'no_subscription' | 'already_today';
  daysLeft?: number;
}
