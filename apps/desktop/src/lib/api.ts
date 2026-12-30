import type {
  Announcement, Bootstrap, Checkin, CheckinResult, CloudConfig, Expense, Gym, Member,
  MemberProfile, Payment, Plan, Session, Staff, Stats, Subscription, SubStatus, Theme,
} from '../types';
import { demoApi } from './mock';

export interface NewMemberInput {
  id?: string;
  code?: string;
  fullName: string;
  phone?: string | null;
  email?: string | null;
  gender?: Member['gender'];
  birthDate?: string | null;
  goal?: string | null;
  notes?: string | null;
}

export interface NewSubscriptionInput {
  memberId: string;
  planId?: string | null;
  startDate?: string;
  price?: number;
  discount?: number;
  method?: Payment['method'];
  note?: string | null;
}

export interface Api {
  bootstrap(): Promise<Bootstrap>;
  registerOwner(input: { fullName: string; gymName: string; email: string; password: string; city?: string }): Promise<Bootstrap>;
  login(input: { email: string; password: string }): Promise<Bootstrap>;
  logout(): Promise<void>;
  loadDemo(): Promise<Bootstrap>;
  resetAll(password: string): Promise<void>;

  updateGym(patch: Partial<Gym>): Promise<Gym>;
  setOpen(open: boolean, mode?: 'auto' | 'manual'): Promise<Gym>;
  changeTheme(theme: Theme): Promise<Gym>;

  listMembers(q?: string): Promise<Member[]>;
  saveMember(input: NewMemberInput): Promise<Member>;
  deleteMember(id: string): Promise<void>;
  memberProfile(id: string): Promise<MemberProfile>;

  listPlans(): Promise<Plan[]>;
  savePlan(input: Partial<Plan> & { name: string }): Promise<Plan>;
  deletePlan(id: string): Promise<void>;

  listSubscriptions(status?: SubStatus | 'all'): Promise<Subscription[]>;
  createSubscription(input: NewSubscriptionInput): Promise<Subscription>;
  setSubscriptionStatus(id: string, status: SubStatus): Promise<Subscription>;

  listPayments(range?: { from?: string; to?: string }): Promise<Payment[]>;
  addPayment(input: { memberId?: string | null; subscriptionId?: string | null; amount: number; method: Payment['method']; note?: string | null }): Promise<Payment>;
  listExpenses(): Promise<Expense[]>;
  addExpense(input: { title: string; category?: string; amount: number; spentAt?: string; note?: string | null }): Promise<Expense>;
  deleteExpense(id: string): Promise<void>;

  listCheckins(day?: string): Promise<Checkin[]>;
  checkIn(memberId: string): Promise<CheckinResult>;

  listAnnouncements(): Promise<Announcement[]>;
  saveAnnouncement(input: Partial<Announcement> & { title: string; body: string }): Promise<Announcement>;
  deleteAnnouncement(id: string): Promise<void>;

  listStaff(): Promise<Staff[]>;
  saveStaff(input: Partial<Staff> & { fullName: string }): Promise<Staff>;
  deleteStaff(id: string): Promise<void>;

  stats(): Promise<Stats>;

  cloudStatus(): Promise<CloudConfig>;
  cloudSignIn(input: { url: string; anonKey: string; email: string; password: string; restore?: boolean }): Promise<CloudConfig>;
  cloudPush(): Promise<CloudConfig>;
  cloudPull(): Promise<CloudConfig>;
  cloudDisconnect(): Promise<CloudConfig>;

  exportBackup(): Promise<string>;
  importBackup(json: string): Promise<{ members: number; subscriptions: number }>;
  writeSqlFile(): Promise<string>;
}

/* ────────────────────────────────────────────────────────────────────────────
   Native bridge: every call becomes a Tauri command handled by Rust.
   In a plain browser (npm run dev / preview) we fall back to the fully
   functional demo backend so the UI can be explored without the desktop build.
   ──────────────────────────────────────────────────────────────────────────── */
const isTauri = typeof window !== 'undefined' && '__TAURI_INTERNALS__' in window;

async function invoke<T>(cmd: string, args?: Record<string, unknown>): Promise<T> {
  const core = await import('@tauri-apps/api/core');
  return core.invoke<T>(cmd, args);
}

export const nativeApi: Api = {
  bootstrap: () => invoke('bootstrap'),
  registerOwner: (input) => invoke('register_owner', { input }),
  login: (input) => invoke('login', { input }),
  logout: () => invoke('logout'),
  loadDemo: () => invoke('load_demo'),
  resetAll: (password) => invoke('reset_all', { password }),

  updateGym: (patch) => invoke('update_gym', { patch }),
  setOpen: (open, mode) => invoke('set_open', { open, mode }),
  changeTheme: (theme) => invoke('change_theme', { theme }),

  listMembers: (q) => invoke('list_members', { q }),
  saveMember: (input) => invoke('save_member', { input }),
  deleteMember: (id) => invoke('delete_member', { id }),
  memberProfile: (id) => invoke('member_profile', { id }),

  listPlans: () => invoke('list_plans'),
  savePlan: (input) => invoke('save_plan', { input }),
  deletePlan: (id) => invoke('delete_plan', { id }),

  listSubscriptions: (status) => invoke('list_subscriptions', { status }),
  createSubscription: (input) => invoke('create_subscription', { input }),
  setSubscriptionStatus: (id, status) => invoke('set_subscription_status', { id, status }),

  listPayments: (range) => invoke('list_payments', { range }),
  addPayment: (input) => invoke('add_payment', { input }),
  listExpenses: () => invoke('list_expenses'),
  addExpense: (input) => invoke('add_expense', { input }),
  deleteExpense: (id) => invoke('delete_expense', { id }),

  listCheckins: (day) => invoke('list_checkins', { day }),
  checkIn: (memberId) => invoke('check_in', { memberId }),

  listAnnouncements: () => invoke('list_announcements'),
  saveAnnouncement: (input) => invoke('save_announcement', { input }),
  deleteAnnouncement: (id) => invoke('delete_announcement', { id }),

  listStaff: () => invoke('list_staff'),
  saveStaff: (input) => invoke('save_staff', { input }),
  deleteStaff: (id) => invoke('delete_staff', { id }),

  stats: () => invoke('stats'),

  cloudStatus: () => invoke('cloud_status'),
  cloudSignIn: (input) => invoke('cloud_sign_in', { input }),
  cloudPush: () => invoke('cloud_push'),
  cloudPull: () => invoke('cloud_pull'),
  cloudDisconnect: () => invoke('cloud_disconnect'),

  exportBackup: () => invoke('backup_export'),
  importBackup: (json) => invoke('backup_import', { json }),
  writeSqlFile: () => invoke('write_sql_file'),
};

export const api: Api = isTauri ? nativeApi : demoApi;
export const MODE: 'native' | 'demo' = isTauri ? 'native' : 'demo';
export type { Session };
