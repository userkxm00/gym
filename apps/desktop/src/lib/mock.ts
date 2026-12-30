/* ============================================================================
   Browser demo backend.
   It implements exactly the same `Api` surface as the Rust/Tauri backend, so
   `npm run dev` gives a fully clickable product (data persisted in
   localStorage) without compiling Rust. The desktop build never uses it.
   ========================================================================== */
import type {
  Announcement, Bootstrap, Checkin, CheckinResult, CloudConfig, Expense, Gym, Member,
  MemberProfile, Payment, Plan, Session, Staff, Stats, Subscription, SubStatus, Theme,
} from '../types';
import type { Api, NewMemberInput, NewSubscriptionInput } from './api';
import { DEFAULT_THEME, addDaysISO, daysBetween, todayISO } from './format';

const KEY = 'gymos.demo.v3';

interface DB {
  owner: { id: string; email: string; fullName: string; password: string } | null;
  session: Session | null;
  gym: Gym | null;
  members: Member[];
  plans: Plan[];
  subs: Subscription[];
  payments: Payment[];
  checkins: Checkin[];
  expenses: Expense[];
  announcements: Announcement[];
  staff: Staff[];
  cloud: CloudConfig;
}

const uid = () => crypto.randomUUID();
const nowISO = () => new Date().toISOString();
const sleep = (ms: number) => new Promise((r) => setTimeout(r, ms));

const emptyCloud = (): CloudConfig => ({
  url: null, anonKey: null, projectRef: null, email: null,
  state: 'offline', lastSyncAt: null, lastError: null, lastPullAt: null,
});

function load(): DB | null {
  try {
    const raw = localStorage.getItem(KEY);
    return raw ? (JSON.parse(raw) as DB) : null;
  } catch {
    return null;
  }
}

let db: DB | null = load();

function save() {
  if (db) localStorage.setItem(KEY, JSON.stringify(db));
}

function freshGym(name: string, city?: string): Gym {
  return {
    id: uid(),
    name,
    slug: name.toLowerCase().replace(/[^\p{L}\p{N}]+/gu, '-').replace(/^-+|-+$/g, '').slice(0, 40) || 'gym',
    logoUrl: null,
    phone: null,
    address: null,
    city: city ?? null,
    country: 'DZ',
    timezone: 'Africa/Algiers',
    currency: 'DZD',
    openTime: '06:00',
    closeTime: '23:00',
    statusMode: 'auto',
    isOpen: false,
    openDays: [1, 2, 3, 4, 5, 6, 7],
    notice: null,
    theme: { ...DEFAULT_THEME },
    portalEnabled: true,
  };
}

function emptyDB(owner: DB['owner'], gym: Gym): DB {
  return {
    owner, session: null, gym,
    members: [], plans: [], subs: [], payments: [], checkins: [],
    expenses: [], announcements: [], staff: [], cloud: emptyCloud(),
  };
}

/* ───────────────────────────────── demo dataset (for sales demos / testing) ── */
const DEMO_NAMES = [
  ['ياسين بومدين', 'male'], ['أمين قصوري', 'male'], ['سارة بن عمر', 'female'],
  ['بلال حمدي', 'male'], ['نور الهدى زروقي', 'female'], ['إسلام منصوري', 'male'],
  ['خالد بوعلام', 'male'], ['مريم عيساوي', 'female'], ['رياض شرفي', 'male'],
  ['سفيان بلحاج', 'male'], ['لينة مرابط', 'female'], ['عبد الرحمن صديقي', 'male'],
  ['إلياس تونسي', 'male'], ['هبة بلقاسم', 'female'], ['وليد عثماني', 'male'],
  ['أنس قدور', 'male'],
] as const;

function buildDemo(): DB {
  const gym = freshGym('نادي أطلس للحديد', 'تلمسان');
  gym.phone = '0550 12 34 56';
  gym.address = 'حي الزيتون، شارع الاستقلال';
  gym.notice = 'عرض خاص: اشتراك 3 أشهر + حصة تجريبية مجانية 🎁';
  const owner = { id: uid(), email: 'owner@atlas.dz', fullName: 'مالك النادي', password: 'demo1234' };
  const d = emptyDB(owner, gym);

  d.plans = [
    { id: uid(), name: 'شهري', kind: 'time', durationDays: 30, sessions: 0, price: 3000, description: 'دخول غير محدود لمدة شهر', color: '#10b981', active: true, sort: 1 },
    { id: uid(), name: 'ثلاثة أشهر', kind: 'time', durationDays: 90, sessions: 0, price: 8000, description: 'توفير 1000 دج', color: '#3b82f6', active: true, sort: 2 },
    { id: uid(), name: 'سنوي', kind: 'time', durationDays: 365, sessions: 0, price: 28000, description: 'أفضل قيمة + برنامج تغذية', color: '#8b5cf6', active: true, sort: 3 },
    { id: uid(), name: '10 حصص مدرب', kind: 'sessions', durationDays: 60, sessions: 10, price: 12000, description: 'حصص شخصية مع مدرب', color: '#f59e0b', active: true, sort: 4 },
  ];

  const today = todayISO();
  d.members = DEMO_NAMES.map(([fullName, gender], i) => ({
    id: uid(),
    code: `M-${String(i + 1).padStart(3, '0')}`,
    fullName,
    phone: `05${(50 + i).toString().padStart(2, '0')} ${(10 + i).toString().padStart(2, '0')} ${(20 + i).toString().padStart(2, '0')} ${(30 + i).toString().padStart(2, '0')}`,
    email: null,
    gender: gender as Member['gender'],
    birthDate: null,
    photoUrl: null,
    goal: ['تضخيم عضلات', 'إنقاص الوزن', 'لياقة عامة', 'تقوية' ][i % 4],
    notes: null,
    status: 'active' as const,
    createdAt: addDaysISO(today, -200 + i * 7),
  }));

  d.subs = d.members.map((m, i) => {
    const plan = d.plans[i % 4];
    const startOffset = [-75, -20, -88, -5, -58, -30, -95, -12, -45, -70, -25, -3, -60, -85, -18, -50][i];
    const start = addDaysISO(today, startOffset);
    const end = addDaysISO(start, plan.durationDays);
    const paid = plan.price;
    return {
      id: uid(), memberId: m.id, planId: plan.id, planName: plan.name,
      startDate: start, endDate: end,
      sessionsTotal: plan.sessions, sessionsLeft: plan.kind === 'sessions' ? Math.max(0, plan.sessions - (i % 7)) : 0,
      price: paid, discount: 0, paidAmount: paid,
      status: (daysBetween(today, end) < 0 ? 'expired' : 'active') as SubStatus,
      notes: null, memberName: m.fullName,
    };
  });

  // payments across the last 6 months so the charts look alive
  const methods: Payment['method'][] = ['cash', 'cash', 'card', 'transfer'];
  d.payments = [];
  for (let monthsAgo = 5; monthsAgo >= 0; monthsAgo--) {
    const day = new Date();
    day.setDate(1);
    day.setMonth(day.getMonth() - monthsAgo);
    const base = 9 + ((monthsAgo * 7) % 11);
    for (let k = 0; k < base; k++) {
      const m = d.members[(monthsAgo * 3 + k) % d.members.length];
      const plan = d.plans[k % 4];
      const when = new Date(day);
      when.setDate(2 + ((k * 3) % 26));
      when.setHours(9 + (k % 11), (k * 13) % 60, 0, 0);
      d.payments.push({
        id: uid(), memberId: m.id, subscriptionId: null, amount: plan.price,
        method: methods[k % 4], note: null, paidAt: when.toISOString(),
        createdBy: 'owner', memberName: m.fullName,
      });
    }
  }

  d.checkins = [];
  for (let dayAgo = 6; dayAgo >= 0; dayAgo--) {
    const count = [14, 9, 17, 21, 12, 18, 7][6 - dayAgo];
    for (let k = 0; k < count; k++) {
      const m = d.members[(dayAgo * 5 + k) % d.members.length];
      const at = new Date();
      at.setDate(at.getDate() - dayAgo);
      at.setHours(7 + ((k * 3) % 15), (k * 17) % 60, 0, 0);
      d.checkins.push({ id: uid(), memberId: m.id, at: at.toISOString(), source: k % 5 === 0 ? 'qr' : 'manual', memberName: m.fullName });
    }
  }

  d.expenses = [
    { id: uid(), title: 'إيجار القاعة', category: 'rent', amount: 45000, spentAt: addDaysISO(today, -8), note: null },
    { id: uid(), title: 'فاتورة الكهرباء', category: 'utilities', amount: 12500, spentAt: addDaysISO(today, -5), note: null },
    { id: uid(), title: 'صيانة أجهزة', category: 'maintenance', amount: 8000, spentAt: addDaysISO(today, -2), note: 'تغيير كابل جهاز السحب' },
  ];

  d.announcements = [
    { id: uid(), title: 'فتح قاعة جديدة للحديد الحر', body: 'تمت إضافة 6 أجهزة جديدة في الطابق الأول، متاحة لجميع المشتركين.', pinned: true, published: true, createdAt: addDaysISO(today, -3) },
    { id: uid(), title: 'توقيت رمضان', body: 'خلال رمضان: الفتح من 20:00 إلى 02:00.', pinned: false, published: true, createdAt: addDaysISO(today, -12) },
  ];

  d.staff = [
    { id: uid(), fullName: 'مالك النادي', email: owner.email, phone: null, role: 'owner', active: true },
    { id: uid(), fullName: 'كريم (مدرب)', email: null, phone: '0555 44 33 22', role: 'trainer', active: true },
  ];

  return d;
}

function requireSession() {
  if (!db || !db.session) throw new Error('الجلسة منتهية — سجّل الدخول مرة أخرى');
  return db;
}

function requireGym(d: DB): Gym {
  if (!d.gym) throw new Error('لا يوجد نادٍ في قاعدة البيانات المحلية');
  return d.gym;
}

function codeFor(d: DB): string {
  const max = d.members.reduce((acc, m) => {
    const n = Number(m.code.replace(/\D/g, ''));
    return Number.isFinite(n) && n > acc ? n : acc;
  }, 0);
  return `M-${String(max + 1).padStart(3, '0')}`;
}

function activeSub(d: DB, memberId: string): Subscription | null {
  const list = d.subs
    .filter((s) => s.memberId === memberId && s.status !== 'cancelled')
    .sort((a, b) => (a.endDate < b.endDate ? 1 : -1));
  return list[0] ?? null;
}

export const demoApi: Api = {
  async bootstrap(): Promise<Bootstrap> {
    await sleep(80);
    if (!db) return { firstRun: true, session: null, gym: null };
    return { firstRun: !db.owner, session: db.session, gym: db.gym };
  },

  async registerOwner(input) {
    await sleep(220);
    if (db?.owner) throw new Error('يوجد حساب مالك مسبقًا على هذا الجهاز');
    const gym = freshGym(input.gymName, input.city);
    const owner = { id: uid(), email: input.email.trim().toLowerCase(), fullName: input.fullName.trim(), password: input.password };
    const gid = gym.id;
    const d = emptyDB(owner, gym);
    d.plans = [
      { id: uid(), name: 'شهري', kind: 'time', durationDays: 30, sessions: 0, price: 3000, description: null, color: '#10b981', active: true, sort: 1 },
      { id: uid(), name: 'ثلاثة أشهر', kind: 'time', durationDays: 90, sessions: 0, price: 8000, description: null, color: '#3b82f6', active: true, sort: 2 },
      { id: uid(), name: 'سنوي', kind: 'time', durationDays: 365, sessions: 0, price: 28000, description: null, color: '#8b5cf6', active: true, sort: 3 },
    ];
    d.staff = [{ id: uid(), fullName: owner.fullName, email: owner.email, phone: null, role: 'owner', active: true }];
    d.session = { userId: owner.id, email: owner.email, fullName: owner.fullName, role: 'owner', gymId: gid };
    db = d;
    save();
    return { firstRun: false, session: d.session, gym: d.gym };
  },

  async login(input) {
    await sleep(180);
    if (!db?.owner) throw new Error('لا يوجد حساب على هذا الجهاز — أكمل الإعداد الأول');
    if (db.owner.email !== input.email.trim().toLowerCase() || db.owner.password !== input.password)
      throw new Error('البريد الإلكتروني أو كلمة المرور غير صحيحة');
    db.session = { userId: db.owner.id, email: db.owner.email, fullName: db.owner.fullName, role: 'owner', gymId: db.gym!.id };
    save();
    return { firstRun: false, session: db.session, gym: db.gym };
  },

  async logout() {
    if (db) { db.session = null; save(); }
  },

  async loadDemo() {
    await sleep(300);
    db = buildDemo();
    db.session = { userId: db.owner!.id, email: db.owner!.email, fullName: db.owner!.fullName, role: 'owner', gymId: db.gym!.id };
    save();
    return { firstRun: false, session: db.session, gym: db.gym };
  },

  async resetAll(_password: string) {
    localStorage.removeItem(KEY);
    db = null;
  },

  async updateGym(patch) {
    const d = requireSession();
    d.gym = { ...requireGym(d), ...patch };
    save();
    return d.gym;
  },

  async setOpen(open, mode) {
    const d = requireSession();
    d.gym = { ...requireGym(d), isOpen: open, statusMode: mode ?? 'manual' };
    save();
    return d.gym;
  },

  async changeTheme(theme: Theme) {
    const d = requireSession();
    d.gym = { ...requireGym(d), theme };
    save();
    return d.gym;
  },

  async listMembers(q) {
    const d = requireSession();
    const term = (q ?? '').trim().toLowerCase();
    const rows = d.members
      .filter((m) => m.status !== 'archived')
      .map((m) => ({ ...m, _sub: activeSub(d, m.id) }))
      .filter((m) => !term || m.fullName.toLowerCase().includes(term) || m.code.toLowerCase().includes(term) || (m.phone ?? '').includes(term))
      .sort((a, b) => (a.createdAt < b.createdAt ? 1 : -1))
      .map(({ _sub, ...m }) => m);
    return rows;
  },

  async saveMember(input: NewMemberInput) {
    const d = requireSession();
    if (input.id) {
      const idx = d.members.findIndex((m) => m.id === input.id);
      if (idx < 0) throw new Error('العضو غير موجود');
      d.members[idx] = { ...d.members[idx], ...input, id: input.id };
      save();
      return d.members[idx];
    }
    const member: Member = {
      id: uid(),
      code: input.code?.trim() || codeFor(d),
      fullName: input.fullName.trim(),
      phone: input.phone ?? null,
      email: input.email ?? null,
      gender: input.gender ?? null,
      birthDate: input.birthDate ?? null,
      photoUrl: null,
      goal: input.goal ?? null,
      notes: input.notes ?? null,
      status: 'active',
      createdAt: nowISO(),
    };
    d.members.unshift(member);
    save();
    return member;
  },

  async deleteMember(id) {
    const d = requireSession();
    d.members = d.members.filter((m) => m.id !== id);
    d.subs = d.subs.filter((s) => s.memberId !== id);
    d.checkins = d.checkins.filter((c) => c.memberId !== id);
    save();
  },

  async memberProfile(id) {
    const d = requireSession();
    const member = d.members.find((m) => m.id === id);
    if (!member) throw new Error('العضو غير موجود');
    const history = d.subs.filter((s) => s.memberId === id).sort((a, b) => (a.startDate < b.startDate ? 1 : -1));
    return {
      member,
      subscription: history[0] ?? null,
      history,
      payments: d.payments.filter((p) => p.memberId === id).sort((a, b) => (a.paidAt < b.paidAt ? 1 : -1)),
      checkins: d.checkins.filter((c) => c.memberId === id).sort((a, b) => (a.at < b.at ? 1 : -1)).slice(0, 20),
    } satisfies MemberProfile;
  },

  async listPlans() {
    const d = requireSession();
    return [...d.plans].sort((a, b) => a.sort - b.sort || a.price - b.price);
  },

  async savePlan(input) {
    const d = requireSession();
    if (input.id) {
      const idx = d.plans.findIndex((p) => p.id === input.id);
      if (idx < 0) throw new Error('العرض غير موجود');
      d.plans[idx] = { ...d.plans[idx], ...input } as Plan;
      save();
      return d.plans[idx];
    }
    const plan: Plan = {
      id: uid(), name: input.name, kind: input.kind ?? 'time',
      durationDays: input.durationDays ?? 30, sessions: input.sessions ?? 0,
      price: input.price ?? 0, description: input.description ?? null,
      color: input.color ?? '#10b981', active: input.active ?? true,
      sort: input.sort ?? d.plans.length + 1,
    };
    d.plans.push(plan);
    save();
    return plan;
  },

  async deletePlan(id) {
    const d = requireSession();
    d.plans = d.plans.filter((p) => p.id !== id);
    save();
  },

  async listSubscriptions(status) {
    const d = requireSession();
    const rows = d.subs
      .map((s) => ({ ...s, memberName: d.members.find((m) => m.id === s.memberId)?.fullName ?? '—' }))
      .filter((s) => !status || status === 'all' || s.status === status)
      .sort((a, b) => (a.endDate < b.endDate ? 1 : -1));
    return rows;
  },

  async createSubscription(input: NewSubscriptionInput) {
    const d = requireSession();
    const member = d.members.find((m) => m.id === input.memberId);
    if (!member) throw new Error('العضو غير موجود');
    const plan = d.plans.find((p) => p.id === input.planId) ?? d.plans[0];
    const start = input.startDate ?? todayISO();
    const price = input.price ?? plan?.price ?? 0;
    const discount = input.discount ?? 0;
    const sub: Subscription = {
      id: uid(), memberId: member.id, planId: plan?.id ?? null, planName: plan?.name ?? 'اشتراك',
      startDate: start, endDate: addDaysISO(start, plan?.durationDays ?? 30),
      sessionsTotal: plan?.sessions ?? 0, sessionsLeft: plan?.sessions ?? 0,
      price, discount, paidAmount: Math.max(0, price - discount),
      status: 'active', notes: input.note ?? null, memberName: member.fullName,
    };
    d.subs.forEach((s) => { if (s.memberId === member.id && s.status === 'active' && s.endDate < todayISO()) s.status = 'expired'; });
    d.subs.unshift(sub);
    if (sub.paidAmount > 0) {
      d.payments.unshift({
        id: uid(), memberId: member.id, subscriptionId: sub.id, amount: sub.paidAmount,
        method: input.method ?? 'cash', note: input.note ?? null, paidAt: nowISO(),
        createdBy: d.session?.fullName ?? null, memberName: member.fullName,
      });
    }
    save();
    return sub;
  },

  async setSubscriptionStatus(id, status) {
    const d = requireSession();
    const sub = d.subs.find((s) => s.id === id);
    if (!sub) throw new Error('الاشتراك غير موجود');
    sub.status = status;
    save();
    return sub;
  },

  async listPayments(range) {
    const d = requireSession();
    return d.payments
      .filter((p) => (!range?.from || p.paidAt.slice(0, 10) >= range.from) && (!range?.to || p.paidAt.slice(0, 10) <= range.to))
      .map((p) => ({ ...p, memberName: d.members.find((m) => m.id === p.memberId)?.fullName ?? '—' }))
      .sort((a, b) => (a.paidAt < b.paidAt ? 1 : -1));
  },

  async addPayment(input) {
    const d = requireSession();
    const payment: Payment = {
      id: uid(), memberId: input.memberId ?? null, subscriptionId: input.subscriptionId ?? null,
      amount: input.amount, method: input.method, note: input.note ?? null, paidAt: nowISO(),
      createdBy: d.session?.fullName ?? null,
      memberName: d.members.find((m) => m.id === input.memberId)?.fullName,
    };
    d.payments.unshift(payment);
    if (payment.subscriptionId) {
      const sub = d.subs.find((s) => s.id === payment.subscriptionId);
      if (sub) sub.paidAmount += payment.amount;
    }
    save();
    return payment;
  },

  async listExpenses() {
    const d = requireSession();
    return [...d.expenses].sort((a, b) => (a.spentAt < b.spentAt ? 1 : -1));
  },

  async addExpense(input) {
    const d = requireSession();
    const expense: Expense = {
      id: uid(), title: input.title, category: input.category ?? 'general',
      amount: input.amount, spentAt: input.spentAt ?? todayISO(), note: input.note ?? null,
    };
    d.expenses.unshift(expense);
    save();
    return expense;
  },

  async deleteExpense(id) {
    const d = requireSession();
    d.expenses = d.expenses.filter((e) => e.id !== id);
    save();
  },

  async listCheckins(day) {
    const d = requireSession();
    const target = day ?? todayISO();
    return d.checkins
      .filter((c) => c.at.slice(0, 10) === target)
      .map((c) => ({ ...c, memberName: d.members.find((m) => m.id === c.memberId)?.fullName ?? '—' }))
      .sort((a, b) => (a.at < b.at ? 1 : -1));
  },

  async checkIn(memberId: string): Promise<CheckinResult> {
    const d = requireSession();
    const member = d.members.find((m) => m.id === memberId);
    if (!member) return { ok: false, reason: 'not_found' };
    const sub = activeSub(d, memberId);
    if (!sub) return { ok: false, member, subscription: null, reason: 'no_subscription' };
    const left = daysBetween(todayISO(), sub.endDate);
    if (sub.status === 'frozen') return { ok: false, member, subscription: sub, reason: 'frozen' };
    if (left < 0) return { ok: false, member, subscription: sub, reason: 'expired', daysLeft: left };
    const already = d.checkins.some((c) => c.memberId === memberId && c.at.slice(0, 10) === todayISO());
    d.checkins.push({ id: uid(), memberId, at: nowISO(), source: 'manual', memberName: member.fullName });
    save();
    return { ok: true, member, subscription: sub, daysLeft: left, reason: already ? 'already_today' : undefined };
  },

  async listAnnouncements() {
    const d = requireSession();
    return [...d.announcements].sort((a, b) => Number(b.pinned) - Number(a.pinned) || (a.createdAt < b.createdAt ? 1 : -1));
  },

  async saveAnnouncement(input) {
    const d = requireSession();
    if (input.id) {
      const idx = d.announcements.findIndex((a) => a.id === input.id);
      if (idx >= 0) {
        d.announcements[idx] = { ...d.announcements[idx], ...input } as Announcement;
        save();
        return d.announcements[idx];
      }
    }
    const item: Announcement = {
      id: uid(), title: input.title, body: input.body,
      pinned: input.pinned ?? false, published: input.published ?? true, createdAt: nowISO(),
    };
    d.announcements.unshift(item);
    save();
    return item;
  },

  async deleteAnnouncement(id) {
    const d = requireSession();
    d.announcements = d.announcements.filter((a) => a.id !== id);
    save();
  },

  async listStaff() {
    const d = requireSession();
    return [...d.staff];
  },

  async saveStaff(input) {
    const d = requireSession();
    if (input.id) {
      const idx = d.staff.findIndex((s) => s.id === input.id);
      if (idx >= 0) {
        d.staff[idx] = { ...d.staff[idx], ...input } as Staff;
        save();
        return d.staff[idx];
      }
    }
    const person: Staff = {
      id: uid(), fullName: input.fullName, email: input.email ?? null, phone: input.phone ?? null,
      role: input.role ?? 'receptionist', active: input.active ?? true,
    };
    d.staff.push(person);
    save();
    return person;
  },

  async deleteStaff(id) {
    const d = requireSession();
    d.staff = d.staff.filter((s) => s.id !== id);
    save();
  },

  async stats(): Promise<Stats> {
    const d = requireSession();
    const today = todayISO();
    const monthStart = today.slice(0, 8) + '01';

    const monthRevenue = d.payments.filter((p) => p.paidAt.slice(0, 10) >= monthStart).reduce((a, p) => a + p.amount, 0);
    const dayRevenue = d.payments.filter((p) => p.paidAt.slice(0, 10) === today).reduce((a, p) => a + p.amount, 0);
    const monthExpenses = d.expenses.filter((e) => e.spentAt >= monthStart).reduce((a, e) => a + e.amount, 0);

    const subs = d.subs.filter((s) => s.status !== 'cancelled');
    const active = subs.filter((s) => s.status === 'active' && daysBetween(today, s.endDate) >= 0);
    const expiring = active.filter((s) => daysBetween(today, s.endDate) <= 7);
    const expired = subs.filter((s) => daysBetween(today, s.endDate) < 0);

    const revenueSeries: Stats['revenueSeries'] = [];
    const attendanceSeries: Stats['attendanceSeries'] = [];
    for (let i = 5; i >= 0; i--) {
      const ref = new Date();
      ref.setDate(1);
      ref.setMonth(ref.getMonth() - i);
      const key = `${ref.getFullYear()}-${String(ref.getMonth() + 1).padStart(2, '0')}`;
      revenueSeries.push({
        label: ref.toLocaleDateString('ar-DZ', { month: 'short' }),
        value: d.payments.filter((p) => p.paidAt.slice(0, 7) === key).reduce((a, p) => a + p.amount, 0),
      });
    }
    for (let i = 6; i >= 0; i--) {
      const ref = new Date();
      ref.setDate(ref.getDate() - i);
      const key = ref.toISOString().slice(0, 10);
      attendanceSeries.push({
        label: ref.toLocaleDateString('ar-DZ', { weekday: 'short' }),
        value: d.checkins.filter((c) => c.at.slice(0, 10) === key).length,
      });
    }

    const planMix = d.plans.map((p) => ({
      name: p.name,
      count: active.filter((s) => s.planId === p.id).length,
      color: p.color,
    }));

    return {
      totalMembers: d.members.length,
      activeMembers: active.length,
      expiring7: expiring.length,
      expired: expired.length,
      todayCheckins: d.checkins.filter((c) => c.at.slice(0, 10) === today).length,
      monthRevenue,
      dayRevenue,
      monthExpenses,
      revenueSeries,
      attendanceSeries,
      expiringList: expiring
        .map((s) => {
          const m = d.members.find((x) => x.id === s.memberId);
          return {
            memberId: s.memberId, memberName: m?.fullName ?? '—', phone: m?.phone ?? null,
            endDate: s.endDate, daysLeft: daysBetween(today, s.endDate),
          };
        })
        .sort((a, b) => a.daysLeft - b.daysLeft)
        .slice(0, 8),
      recentPayments: [...d.payments].sort((a, b) => (a.paidAt < b.paidAt ? 1 : -1)).slice(0, 6),
      planMix,
    };
  },

  async cloudStatus() {
    return requireSession().cloud;
  },

  async cloudSignIn(input) {
    const d = requireSession();
    await sleep(700);
    if (!input.url.startsWith('http')) throw new Error('رابط المشروع غير صالح (مثال: https://xxxx.supabase.co)');
    if (input.anonKey.length < 20) throw new Error('مفتاح anon غير صالح');
    const ref = input.url.replace(/^https?:\/\//, '').split('.')[0];
    d.cloud = {
      url: input.url.replace(/\/$/, ''),
      anonKey: input.anonKey,
      projectRef: ref,
      email: input.email,
      state: 'linked',
      lastSyncAt: new Date().toISOString(),
      lastError: null,
      lastPullAt: new Date().toISOString(),
    };
    save();
    return d.cloud;
  },

  async cloudPush() {
    const d = requireSession();
    await sleep(900);
    if (d.cloud.state !== 'linked') throw new Error('لا يوجد اتصال بـ Supabase');
    d.cloud = { ...d.cloud, lastSyncAt: new Date().toISOString(), lastError: null };
    save();
    return d.cloud;
  },

  async cloudPull() {
    const d = requireSession();
    await sleep(900);
    if (d.cloud.state !== 'linked') throw new Error('لا يوجد اتصال بـ Supabase');
    d.cloud = { ...d.cloud, lastPullAt: new Date().toISOString(), lastError: null };
    save();
    return d.cloud;
  },

  async cloudDisconnect() {
    const d = requireSession();
    d.cloud = emptyCloud();
    save();
    return d.cloud;
  },

  async exportBackup() {
    const d = requireSession();
    return JSON.stringify(
      { app: 'gymos', version: 1, exportedAt: nowISO(), gym: d.gym, members: d.members, plans: d.plans, subscriptions: d.subs, payments: d.payments, checkins: d.checkins, expenses: d.expenses, announcements: d.announcements, staff: d.staff },
      null, 2,
    );
  },

  async importBackup(json) {
    const d = requireSession();
    const parsed = JSON.parse(json) as Partial<DB> & { subscriptions?: Subscription[] };
    if (!parsed.members) throw new Error('ملف النسخة الاحتياطية غير صالح');
    d.members = parsed.members ?? [];
    d.plans = parsed.plans ?? d.plans;
    d.subs = parsed.subscriptions ?? [];
    d.payments = parsed.payments ?? [];
    d.checkins = parsed.checkins ?? [];
    d.expenses = parsed.expenses ?? [];
    d.announcements = parsed.announcements ?? [];
    if (parsed.gym) d.gym = parsed.gym;
    save();
    return { members: d.members.length, subscriptions: d.subs.length };
  },

  async writeSqlFile() {
    await sleep(150);
    return 'demo-mode: sql/gym_supabase_full.sql في مجلد المشروع';
  },
};
