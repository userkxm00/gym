import { useEffect, useRef, useState } from 'react';
import {
  Building2, Clock, Cloud, Database, Download, Globe, KeyRound, Loader2, Palette,
  ShieldAlert, Trash2, Upload, UserPlus, Users, Check, ExternalLink, RefreshCw,
} from 'lucide-react';
import { MODE, api } from '../lib/api';
import { CURRENCIES, PRESETS, relativeTime } from '../lib/format';
import { useAsync } from '../lib/hooks';
import { useApp } from '../store';
import type { CloudConfig, Gym, Theme } from '../types';
import {
  Badge, Button, Card, Field, Input, Modal, PageHeader, Segmented, Select, Switch, Textarea, Avatar,
} from '../components/ui';

type Section = 'gym' | 'hours' | 'theme' | 'portal' | 'cloud' | 'backup' | 'staff';

export function SettingsPage() {
  const [section, setSection] = useState<Section>('gym');
  return (
    <div className="anim-in">
      <PageHeader title="الإعدادات" subtitle="خصّص البرنامج والموقع باسم صالتك وألوانها" />

      <div className="mb-4 overflow-x-auto">
        <Segmented<Section>
          value={section}
          onChange={setSection}
          options={[
            { value: 'gym', label: 'بيانات النادي' },
            { value: 'hours', label: 'التوقيت والفتح' },
            { value: 'theme', label: 'الثيم والألوان' },
            { value: 'portal', label: 'الموقع' },
            { value: 'cloud', label: 'Supabase' },
            { value: 'backup', label: 'النسخ الاحتياطي' },
            { value: 'staff', label: 'الموظفون' },
          ]}
        />
      </div>

      {section === 'gym' && <GymSection />}
      {section === 'hours' && <HoursSection />}
      {section === 'theme' && <ThemeSection />}
      {section === 'portal' && <PortalSection />}
      {section === 'cloud' && <CloudSection />}
      {section === 'backup' && <BackupSection />}
      {section === 'staff' && <StaffSection />}
    </div>
  );
}

/* ─────────────────────────────────────────────────────────────── gym info ── */
function GymSection() {
  const { gym, setGym, toast } = useApp();
  const [form, setForm] = useState<Partial<Gym>>(gym ?? {});
  useEffect(() => { setForm(gym ?? {}); }, [gym]);

  const save = async (e: React.FormEvent) => {
    e.preventDefault();
    try {
      const g = await api.updateGym(form);
      setGym(g);
      toast('تم حفظ بيانات النادي');
    } catch (err) { toast((err as Error).message, 'error'); }
  };

  return (
    <Card className="max-w-3xl p-5">
      <p className="mb-4 flex items-center gap-2 text-sm font-semibold"><Building2 size={16} /> هوية النادي</p>
      <form onSubmit={save} className="grid grid-cols-1 gap-3 sm:grid-cols-2">
        <Field label="اسم النادي" className="sm:col-span-2">
          <Input value={form.name ?? ''} onChange={(e) => setForm({ ...form, name: e.target.value })} />
        </Field>
        <Field label="المعرّف في الرابط (slug)" hint="يُستخدم في رابط موقع الزبائن: /g/your-slug">
          <Input dir="ltr" className="text-start font-mono" value={form.slug ?? ''} onChange={(e) => setForm({ ...form, slug: e.target.value.replace(/[^a-z0-9-]/gi, '-').toLowerCase() })} />
        </Field>
        <Field label="العملة">
          <Select value={form.currency ?? 'DZD'} onChange={(e) => setForm({ ...form, currency: e.target.value })}>
            {Object.keys(CURRENCIES).map((c) => <option key={c} value={c}>{c} — {CURRENCIES[c]}</option>)}
          </Select>
        </Field>
        <Field label="الهاتف"><Input dir="ltr" className="text-start" value={form.phone ?? ''} onChange={(e) => setForm({ ...form, phone: e.target.value })} /></Field>
        <Field label="المدينة"><Input value={form.city ?? ''} onChange={(e) => setForm({ ...form, city: e.target.value })} /></Field>
        <Field label="العنوان" className="sm:col-span-2"><Input value={form.address ?? ''} onChange={(e) => setForm({ ...form, address: e.target.value })} /></Field>
        <Field label="رابط الشعار (URL)" className="sm:col-span-2" hint="اتركه فارغًا لاستخدام أيقونة مخصصة">
          <Input dir="ltr" className="text-start" value={form.logoUrl ?? ''} onChange={(e) => setForm({ ...form, logoUrl: e.target.value })} />
        </Field>
        <Field label="ملاحظة تظهر في الموقع" className="sm:col-span-2">
          <Textarea rows={2} value={form.notice ?? ''} onChange={(e) => setForm({ ...form, notice: e.target.value })} placeholder="عرض خاص هذا الأسبوع…" />
        </Field>
        <div className="sm:col-span-2"><Button type="submit" variant="primary">حفظ التغييرات</Button></div>
      </form>
    </Card>
  );
}

/* ──────────────────────────────────────────────────────────────── opening ── */
function HoursSection() {
  const { gym, setGym, toast } = useApp();
  const [form, setForm] = useState<Gym | null>(gym);
  const days = ['الاثنين', 'الثلاثاء', 'الأربعاء', 'الخميس', 'الجمعة', 'السبت', 'الأحد'];

  useEffect(() => { if (gym) setForm(gym); }, [gym]);

  if (!gym || !form) return null;

  const save = async () => {
    const g = await api.updateGym({
      openTime: form.openTime, closeTime: form.closeTime, openDays: form.openDays,
      statusMode: form.statusMode, isOpen: form.isOpen, timezone: form.timezone,
    });
    setGym(g);
    toast('تم حفظ التوقيت');
  };

  const toggleDay = (d: number) => {
    const has = form.openDays.includes(d);
    setForm({ ...form, openDays: has ? form.openDays.filter((x) => x !== d) : [...form.openDays, d].sort() });
  };

  return (
    <div className="grid max-w-4xl grid-cols-1 gap-3 lg:grid-cols-2">
      <Card className="p-5">
        <p className="mb-4 flex items-center gap-2 text-sm font-semibold"><Clock size={16} /> توقيت العمل</p>
        <div className="grid grid-cols-2 gap-3">
          <Field label="الفتح"><Input type="time" value={form.openTime} onChange={(e) => setForm({ ...form, openTime: e.target.value })} /></Field>
          <Field label="الإغلاق"><Input type="time" value={form.closeTime} onChange={(e) => setForm({ ...form, closeTime: e.target.value })} /></Field>
        </div>
        <Field label="المنطقة الزمنية" className="mt-3">
          <Select value={form.timezone} onChange={(e) => setForm({ ...form, timezone: e.target.value })}>
            {['Africa/Algiers', 'Africa/Casablanca', 'Africa/Tunis', 'Africa/Cairo', 'Asia/Riyadh', 'Asia/Dubai', 'Europe/Paris', 'UTC']
              .map((tz) => <option key={tz} value={tz}>{tz}</option>)}
          </Select>
        </Field>
        <p className="mb-2 mt-4 text-[.78rem] font-semibold text-muted">أيام العمل</p>
        <div className="flex flex-wrap gap-1.5">
          {days.map((label, i) => {
            const d = i + 1;
            const active = form.openDays.includes(d);
            return (
              <button key={d} type="button" onClick={() => toggleDay(d)}
                className="rounded-lg border px-2.5 py-1.5 text-[.74rem] font-semibold transition"
                style={{
                  borderColor: active ? 'color-mix(in oklab,var(--accent) 45%,var(--border))' : 'var(--border)',
                  background: active ? 'color-mix(in oklab,var(--accent) 14%,transparent)' : 'var(--panel-2)',
                  color: active ? 'var(--text)' : 'var(--muted)',
                }}>
                {label}
              </button>
            );
          })}
        </div>
        <Button variant="primary" className="mt-4" onClick={save}>حفظ</Button>
      </Card>

      <Card className="h-fit p-5">
        <p className="mb-1 text-sm font-semibold">حالة النادي الآن</p>
        <p className="mb-4 text-[.74rem] text-muted">«تلقائي» يتبع الجدول أعلاه، و«يدوي» يتجاهله حتى تعيد التبديل.</p>

        <div className="space-y-3">
          <div className="flex items-center justify-between rounded-xl border border-line bg-panel2 px-3 py-2.5">
            <span className="text-[.82rem]">الوضع</span>
            <Segmented<'auto' | 'manual'>
              value={form.statusMode}
              onChange={(v) => setForm({ ...form, statusMode: v })}
              options={[{ value: 'auto', label: 'تلقائي' }, { value: 'manual', label: 'يدوي' }]}
            />
          </div>
          <div className="flex items-center justify-between rounded-xl border border-line bg-panel2 px-3 py-2.5">
            <span className="text-[.82rem]">مفتوح الآن (وضع يدوي)</span>
            <Switch checked={form.isOpen} onChange={(v) => setForm({ ...form, isOpen: v })} />
          </div>
          <div className="rounded-xl border border-line bg-panel2 p-3 text-[.74rem] leading-relaxed text-muted">
            <Globe size={13} className="me-1 inline" />
            الزر في الأعلى (الهيدر) يبدّل الحالة فورًا ويحدّث موقع الزبائن عند المزامنة.
          </div>
        </div>
      </Card>
    </div>
  );
}

/* ────────────────────────────────────────────────────────────────── theme ── */
function ThemeSection() {
  const { gym, setGym, toast } = useApp();
  const [theme, setTheme] = useState<Theme>(gym?.theme ?? { preset: 'emerald', accent: '#10b981', mode: 'dark', radius: 16, font: 'Cairo' });

  const apply = async (next: Theme) => {
    setTheme(next);
    document.documentElement.style.setProperty('--accent', next.accent);
    document.documentElement.style.setProperty('--radius', `${next.radius}px`);
    document.documentElement.setAttribute('data-mode', next.mode);
    const g = await api.changeTheme(next);
    setGym(g);
  };

  return (
    <div className="grid max-w-4xl grid-cols-1 gap-3 lg:grid-cols-2">
      <Card className="p-5">
        <p className="mb-4 flex items-center gap-2 text-sm font-semibold"><Palette size={16} /> الألوان والثيم</p>

        <p className="mb-2 text-[.78rem] font-semibold text-muted">ثيمات جاهزة</p>
        <div className="grid grid-cols-4 gap-2">
          {PRESETS.map((p) => (
            <button key={p.id} onClick={() => apply({ ...theme, preset: p.id, accent: p.accent })}
              className="group rounded-xl border p-2 text-center transition"
              style={{ borderColor: theme.preset === p.id ? p.accent : 'var(--border)', background: 'var(--panel-2)' }}>
              <span className="mx-auto mb-1.5 block h-8 w-8 rounded-lg" style={{ background: p.accent }} />
              <span className="text-[.68rem] text-muted">{p.name}</span>
              {theme.preset === p.id && <Check size={12} className="mx-auto mt-1" style={{ color: p.accent }} />}
            </button>
          ))}
        </div>

        <div className="mt-4 grid grid-cols-2 gap-3">
          <Field label="لون مخصص">
            <div className="flex gap-2">
              <input type="color" value={theme.accent} onChange={(e) => apply({ ...theme, accent: e.target.value, preset: 'custom' })}
                className="h-9 w-12 cursor-pointer rounded-lg border border-line bg-transparent" />
              <Input dir="ltr" className="text-start font-mono" value={theme.accent}
                onChange={(e) => apply({ ...theme, accent: e.target.value, preset: 'custom' })} />
            </div>
          </Field>
          <Field label="الوضع">
            <Segmented<'dark' | 'light'>
              value={theme.mode}
              onChange={(v) => apply({ ...theme, mode: v })}
              options={[{ value: 'dark', label: 'داكن' }, { value: 'light', label: 'فاتح' }]}
            />
          </Field>
        </div>

        <Field label={`انحناء الحواف: ${theme.radius}px`} className="mt-3">
          <input type="range" min={4} max={28} value={theme.radius}
            onChange={(e) => apply({ ...theme, radius: Number(e.target.value) })}
            className="w-full accent-[var(--accent)]" />
        </Field>

        <Button variant="primary" className="mt-4" onClick={() => toast('تم حفظ الثيم — سيظهر في الموقع أيضًا بعد المزامنة')}>
          حفظ الثيم
        </Button>
      </Card>

      <Card className="h-fit overflow-hidden">
        <div className="border-b border-line px-4 py-2.5 text-[.74rem] font-semibold text-muted">معاينة مباشرة</div>
        <div className="space-y-3 p-4">
          <div className="rounded-xl p-4 accent-grad text-[var(--accent-ink)]">
            <p className="text-[.7rem] opacity-80">بطاقة العضوية</p>
            <p className="text-lg font-bold">{gym?.name}</p>
            <p className="num mt-1 text-[.74rem] opacity-90">M-001 · نشط · 30 يوم</p>
          </div>
          <div className="flex gap-2">
            <Button variant="primary" size="sm">زر أساسي</Button>
            <Button size="sm">زر ثانوي</Button>
            <Badge tone="accent">شارة</Badge>
          </div>
          <div className="rounded-xl border border-line bg-panel2 p-3">
            <p className="text-[.72rem] text-muted">حقول وإدخالات</p>
            <Input className="mt-2" placeholder="اسم العضو…" />
          </div>
        </div>
      </Card>
    </div>
  );
}

/* ───────────────────────────────────────────────────────────────── portal ── */
function PortalSection() {
  const { gym, setGym, toast, session } = useApp();
  const cloud = useAsync(() => api.cloudStatus(), []);
  const [url, setUrl] = useState('');
  useEffect(() => { setUrl(localStorage.getItem('gymos.portalUrl') ?? ''); }, []);

  const togglePortal = async (v: boolean) => {
    const g = await api.updateGym({ portalEnabled: v });
    setGym(g);
    toast(v ? 'تم تفعيل الموقع' : 'تم إيقاف الموقع');
  };

  return (
    <div className="max-w-3xl space-y-3">
      <Card className="p-5">
        <div className="flex flex-wrap items-center justify-between gap-3">
          <div>
            <p className="flex items-center gap-2 text-sm font-semibold"><Globe size={16} /> موقع الزبائن</p>
            <p className="mt-1 text-[.76rem] text-muted">صفحة عامة تعرض حالة الفتح، التوقيت، الأيام المتبقية والإعلانات.</p>
          </div>
          <Switch checked={gym?.portalEnabled ?? false} onChange={togglePortal} label="تفعيل الموقع" />
        </div>

        <div className="mt-4 space-y-3">
          <Field label="رابط الموقع المنشور (Vercel / Netlify / أي استضافة)" hint="اتركه فارغًا إن لم تنشره بعد — يمكنك لصقه لاحقًا">
            <div className="flex gap-2">
              <Input dir="ltr" className="text-start" placeholder="https://atlas-gym.vercel.app" value={url} onChange={(e) => setUrl(e.target.value)} />
              <Button onClick={() => { localStorage.setItem('gymos.portalUrl', url); toast('تم الحفظ'); }}>حفظ</Button>
              {url && <Button icon={<ExternalLink size={14} />} onClick={() => window.open(url, '_blank')}>فتح</Button>}
            </div>
          </Field>

          <div className="rounded-xl border border-line bg-panel2 p-3 text-[.76rem] leading-relaxed text-muted">
            <p className="mb-1 font-semibold text-ink">الرابط الخاص بصالتك</p>
            <p className="font-mono text-[.72rem]" dir="ltr">{url || 'https://your-site.pages.dev'}/?gym=<span className="text-[var(--accent)]">{gym?.slug}</span></p>
          </div>

          <div className="grid grid-cols-2 gap-2 sm:grid-cols-4">
            {[
              ['حالة الفتح', gym?.statusMode === 'manual' ? (gym.isOpen ? 'يدوي: مفتوح' : 'يدوي: مغلق') : 'تلقائي'],
              ['التوقيت', `${gym?.openTime} — ${gym?.closeTime}`],
              ['Supabase', cloud.data?.state === 'linked' ? 'متصل' : 'غير متصل'],
              ['الحساب', session?.email ?? '—'],
            ].map(([k, v]) => (
              <div key={k} className="rounded-lg border border-line bg-panel2 p-2.5">
                <p className="text-[.66rem] text-muted">{k}</p>
                <p className="mt-0.5 truncate text-[.76rem] font-semibold">{v}</p>
              </div>
            ))}
          </div>
        </div>
      </Card>

      <Card className="p-5">
        <p className="text-sm font-semibold">نشر الموقع (3 خطوات)</p>
        <ol className="mt-2 space-y-1.5 text-[.78rem] text-muted">
          <li>1. اربط Supabase من تبويب «Supabase» وشغّل ملف SQL.</li>
          <li>2. انشر مجلد <span className="font-mono text-ink">apps/web</span> على Vercel مع متغيرات البيئة <span className="font-mono text-ink">NEXT_PUBLIC_SUPABASE_URL</span> و <span className="font-mono text-ink">NEXT_PUBLIC_SUPABASE_ANON_KEY</span>.</li>
          <li>3. افتح الرابط — حالة النادي تُحدَّث كل 30 ثانية تلقائيًا.</li>
        </ol>
      </Card>
    </div>
  );
}

/* ─────────────────────────────────────────────────────────────────── cloud ── */
function CloudSection() {
  const { toast, session } = useApp();
  const cloud = useAsync(() => api.cloudStatus(), []);
  const [form, setForm] = useState({ url: '', anonKey: '', email: '', password: '' });
  const [busy, setBusy] = useState<string | null>(null);
  const [sqlPath, setSqlPath] = useState<string | null>(null);
  const [copied, setCopied] = useState(false);
  const c = cloud.data as CloudConfig | null;

  const run = async (key: string, fn: () => Promise<unknown>, ok: string) => {
    setBusy(key);
    try { await fn(); toast(ok); cloud.reload(); }
    catch (e) { toast((e as Error).message, 'error'); }
    finally { setBusy(null); }
  };

  const sqlSnippet = '-- Supabase ▸ SQL Editor ▸ New query → الصق محتوى gym_supabase_full.sql ثم Run';

  return (
    <div className="max-w-3xl space-y-3">
      <Card className="p-5">
        <div className="flex flex-wrap items-start justify-between gap-3">
          <div>
            <p className="flex items-center gap-2 text-sm font-semibold"><Cloud size={16} /> اتصال Supabase</p>
            <p className="mt-1 text-[.76rem] text-muted">اختياري — يُفعّل موقع الزبائن، النسخ السحابي، والاستعادة على حاسوب آخر.</p>
          </div>
          <Badge tone={c?.state === 'linked' ? 'good' : 'neutral'}>
            {c?.state === 'linked' ? 'متصل' : 'غير متصل'}
          </Badge>
        </div>

        {c?.state === 'linked' ? (
          <div className="mt-4 space-y-3">
            <div className="grid grid-cols-2 gap-2 sm:grid-cols-3">
              {[
                ['المشروع', c.projectRef ?? '—'],
                ['الحساب', c.email ?? '—'],
                ['آخر رفع', relativeTime(c.lastSyncAt)],
                ['آخر سحب', relativeTime(c.lastPullAt)],
                ['الرابط', c.url?.replace('https://', '') ?? '—'],
              ].map(([k, v]) => (
                <div key={k} className="rounded-lg border border-line bg-panel2 p-2.5">
                  <p className="text-[.66rem] text-muted">{k}</p>
                  <p className="mt-0.5 truncate text-[.74rem] font-semibold" dir="auto">{v}</p>
                </div>
              ))}
            </div>
            <div className="flex flex-wrap gap-2">
              <Button variant="primary" icon={<Upload size={14} />} disabled={busy === 'push'}
                onClick={() => run('push', () => api.cloudPush(), 'تم رفع البيانات إلى Supabase')}>
                {busy === 'push' ? 'جارٍ الرفع…' : 'رفع البيانات (Sync)'}
              </Button>
              <Button icon={<Download size={14} />} disabled={busy === 'pull'}
                onClick={() => run('pull', () => api.cloudPull(), 'تم سحب التحديثات')}>
                {busy === 'pull' ? 'جارٍ السحب…' : 'سحب التحديثات'}
              </Button>
              <Button icon={<RefreshCw size={14} />} onClick={() => cloud.reload()}>تحديث الحالة</Button>
              <Button variant="danger" icon={<Trash2 size={14} />}
                onClick={() => run('disc', () => api.cloudDisconnect(), 'تم فصل الاتصال (البيانات المحلية سليمة)')}>
                فصل الاتصال
              </Button>
            </div>
          </div>
        ) : (
          <div className="mt-4 space-y-3">
            <div className="rounded-xl border border-line bg-panel2 p-3 text-[.76rem] leading-relaxed text-muted">
              <p className="font-semibold text-ink">1) أنشئ مشروعًا في Supabase</p>
              <p>supabase.com ← New project ← اختر الاسم والمنطقة وكلمة سر قاعدة البيانات.</p>
              <p className="mt-2 font-semibold text-ink">2) شغّل ملف SQL</p>
              <p>Project Settings ← API لنسخ الرابط والمفتاح، ثم SQL Editor ← الصق الملف ← Run.</p>
              <div className="mt-2 flex flex-wrap gap-2">
                <Button size="sm" icon={<Database size={13} />} onClick={async () => {
                  const p = await api.writeSqlFile();
                  setSqlPath(p);
                  toast('تم إنشاء ملف SQL');
                }}>إنشاء ملف SQL</Button>
                <Button size="sm" icon={<KeyRound size={13} />} onClick={() => { navigator.clipboard?.writeText(sqlSnippet); setCopied(true); setTimeout(() => setCopied(false), 2000); }}>
                  {copied ? 'تم النسخ' : 'نسخ الملاحظة'}
                </Button>
              </div>
              {sqlPath && <p className="mt-2 break-all rounded-md bg-panel px-2 py-1 font-mono text-[.66rem]">{sqlPath}</p>}
            </div>

            <div className="grid grid-cols-1 gap-3">
              <Field label="Project URL"><Input dir="ltr" className="text-start" placeholder="https://xxxx.supabase.co" value={form.url} onChange={(e) => setForm({ ...form, url: e.target.value })} /></Field>
              <Field label="anon public key"><Input dir="ltr" className="text-start" placeholder="eyJhbGciOiJIUzI1NiIs…" value={form.anonKey} onChange={(e) => setForm({ ...form, anonKey: e.target.value })} /></Field>
              <div className="grid grid-cols-2 gap-3">
                <Field label="بريد المالك في Supabase"><Input dir="ltr" className="text-start" value={form.email || (session?.email ?? '')} onChange={(e) => setForm({ ...form, email: e.target.value })} /></Field>
                <Field label="كلمة المرور"><Input type="password" dir="ltr" className="text-start" value={form.password} onChange={(e) => setForm({ ...form, password: e.target.value })} /></Field>
              </div>
            </div>

            <Button variant="primary" icon={<Cloud size={14} />} disabled={busy === 'in'}
              onClick={() => run('in', () => api.cloudSignIn({ ...form, email: form.email || session?.email || '' }), 'تم الاتصال بـ Supabase')}>
              {busy === 'in' ? <Loader2 size={14} className="animate-spin" /> : null} اتصال وربط
            </Button>
            {MODE === 'demo' && <p className="text-[.7rem] text-amber-300">وضع العرض التجريبي: الاتصال محاكى فقط.</p>}
          </div>
        )}
      </Card>
    </div>
  );
}

/* ────────────────────────────────────────────────────────────────── backup ── */
function BackupSection() {
  const { toast, reload } = useApp();
  const fileRef = useRef<HTMLInputElement>(null);
  const [sqlPath, setSqlPath] = useState<string | null>(null);
  const [resetOpen, setResetOpen] = useState(false);

  const exportBackup = async () => {
    const json = await api.exportBackup();
    const url = URL.createObjectURL(new Blob([json], { type: 'application/json' }));
    const a = document.createElement('a');
    a.href = url;
    a.download = `gymos-backup-${new Date().toISOString().slice(0, 10)}.json`;
    a.click();
    URL.revokeObjectURL(url);
    toast('تم تنزيل النسخة الاحتياطية');
  };

  const importBackup = async (file: File) => {
    const text = await file.text();
    try {
      const res = await api.importBackup(text);
      toast(`تم الاستيراد: ${res.members} عضو، ${res.subscriptions} اشتراك`);
      reload();
    } catch (e) { toast((e as Error).message, 'error'); }
  };

  return (
    <div className="max-w-3xl space-y-3">
      <Card className="p-5">
        <p className="flex items-center gap-2 text-sm font-semibold"><Database size={16} /> نسخة احتياطية كاملة</p>
        <p className="mt-1 text-[.76rem] text-muted">ملف JSON واحد يحتوي الأعضاء، الاشتراكات، المدفوعات، الحضور والإعدادات.</p>
        <div className="mt-3 flex flex-wrap gap-2">
          <Button variant="primary" icon={<Download size={14} />} onClick={exportBackup}>تنزيل نسخة</Button>
          <Button icon={<Upload size={14} />} onClick={() => fileRef.current?.click()}>استيراد نسخة</Button>
          <input ref={fileRef} type="file" accept="application/json" className="hidden"
            onChange={(e) => { const f = e.target.files?.[0]; if (f) importBackup(f); e.target.value = ''; }} />
          <Button icon={<Database size={14} />} onClick={async () => setSqlPath(await api.writeSqlFile())}>ملف SQL لـ Supabase</Button>
        </div>
        {sqlPath && <p className="mt-3 break-all rounded-lg bg-panel2 px-3 py-2 font-mono text-[.68rem] text-muted">{sqlPath}</p>}
      </Card>

      <Card className="border-rose-500/25 p-5">
        <p className="flex items-center gap-2 text-sm font-semibold text-rose-300"><ShieldAlert size={16} /> منطقة الخطر</p>
        <p className="mt-1 text-[.76rem] text-muted">
          حذف كل البيانات المحلية وحساب المالك. لا يمكن التراجع — نزّل نسخة احتياطية أولًا.
        </p>
        <Button variant="danger" className="mt-3" icon={<Trash2 size={14} />} onClick={() => setResetOpen(true)}>حذف كل البيانات</Button>
      </Card>

      <Modal open={resetOpen} onClose={() => setResetOpen(false)} title="تأكيد الحذف النهائي"
        subtitle="سيُعاد البرنامج إلى حالة أول تشغيل"
        footer={<><Button onClick={() => setResetOpen(false)}>إلغاء</Button>
          <Button variant="danger" onClick={async () => { await api.resetAll(''); setResetOpen(false); await reload(); toast('تم حذف البيانات'); }}>حذف نهائي</Button></>}>
        <p className="text-sm text-muted">اكتب كلمة مرور المالك لتأكيد العملية في النسخة الكاملة. في وضع العرض التجريبي ستُحذف البيانات فورًا.</p>
      </Modal>
    </div>
  );
}

/* ─────────────────────────────────────────────────────────────────── staff ── */
function StaffSection() {
  const { toast, bump } = useApp();
  const staff = useAsync(() => api.listStaff(), []);
  const [open, setOpen] = useState(false);
  const [form, setForm] = useState({ fullName: '', email: '', phone: '', role: 'receptionist' as const });

  const add = async () => {
    if (!form.fullName.trim()) return toast('اكتب الاسم', 'error');
    await api.saveStaff(form);
    toast('تمت إضافة الموظف');
    setOpen(false); setForm({ fullName: '', email: '', phone: '', role: 'receptionist' });
    staff.reload(); bump();
  };

  const remove = async (id: string) => {
    if (!window.confirm('حذف الموظف؟')) return;
    await api.deleteStaff(id);
    staff.reload(); bump();
  };

  const roleLabel: Record<string, string> = {
    owner: 'مالك', manager: 'مدير', trainer: 'مدرب', receptionist: 'استقبال',
  };

  return (
    <div className="max-w-3xl space-y-3">
      <Card className="p-5">
        <div className="flex flex-wrap items-center justify-between gap-2">
          <p className="flex items-center gap-2 text-sm font-semibold"><Users size={16} /> فريق العمل</p>
          <Button variant="primary" size="sm" icon={<UserPlus size={14} />} onClick={() => setOpen(true)}>إضافة موظف</Button>
        </div>
        <div className="mt-4 divide-y divide-line overflow-hidden rounded-xl border border-line">
          {(staff.data ?? []).map((s) => (
            <div key={s.id} className="flex items-center gap-3 px-3 py-2.5">
              <Avatar name={s.fullName} size={34} />
              <div className="min-w-0 flex-1">
                <p className="truncate text-[.84rem] font-medium">{s.fullName}</p>
                <p className="truncate text-[.68rem] text-muted">{s.email ?? s.phone ?? '—'}</p>
              </div>
              <Badge tone={s.role === 'owner' ? 'accent' : 'neutral'}>{roleLabel[s.role]}</Badge>
              {s.role !== 'owner' && <button onClick={() => remove(s.id)} className="text-muted hover:text-rose-400"><Trash2 size={14} /></button>}
            </div>
          ))}
          {!staff.data?.length && <p className="px-3 py-6 text-center text-[.78rem] text-muted">لا يوجد موظفون</p>}
        </div>
        <p className="mt-3 text-[.7rem] leading-relaxed text-muted">
          حساب الموظف محلي للعرض في النسخة الحالية؛ تسجيل دخولهم بصلاحيات محدودة يأتي عبر Supabase Auth (خارطة الطريق).
        </p>
      </Card>

      <Modal open={open} onClose={() => setOpen(false)} title="موظف جديد"
        footer={<><Button onClick={() => setOpen(false)}>إلغاء</Button><Button variant="primary" onClick={add}>إضافة</Button></>}>
        <div className="space-y-3">
          <Field label="الاسم"><Input value={form.fullName} onChange={(e) => setForm({ ...form, fullName: e.target.value })} /></Field>
          <div className="grid grid-cols-2 gap-3">
            <Field label="البريد"><Input dir="ltr" className="text-start" value={form.email} onChange={(e) => setForm({ ...form, email: e.target.value })} /></Field>
            <Field label="الهاتف"><Input dir="ltr" className="text-start" value={form.phone} onChange={(e) => setForm({ ...form, phone: e.target.value })} /></Field>
          </div>
          <Field label="الدور">
            <Select value={form.role} onChange={(e) => setForm({ ...form, role: e.target.value as typeof form.role })}>
              <option value="receptionist">استقبال</option>
              <option value="trainer">مدرب</option>
              <option value="manager">مدير</option>
            </Select>
          </Field>
        </div>
      </Modal>
    </div>
  );
}
