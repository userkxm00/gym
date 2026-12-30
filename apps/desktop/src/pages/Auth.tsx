import { useState } from 'react';
import {
  ArrowLeft, Check, Cloud, Database, Download, Dumbbell, KeyRound, Loader2,
  Lock, Mail, ShieldCheck, Sparkles, Store, User,
} from 'lucide-react';
import { api } from '../lib/api';
import { Button, Card, Field, Input, Modal } from '../components/ui';
import { useApp } from '../store';

/* ───────────────────────────────────────────────────────────── brand panel ── */
function BrandPanel({ title, points }: { title: string; points: string[] }) {
  return (
    <div className="hero-grid relative hidden flex-1 overflow-hidden lg:block">
      <div className="relative z-10 flex h-full flex-col justify-between p-10">
        <div className="flex items-center gap-2.5">
          <span className="grid h-10 w-10 place-items-center rounded-xl accent-grad text-[var(--accent-ink)]"><Dumbbell size={20} /></span>
          <div className="leading-tight">
            <p className="font-bold">GYM OS</p>
            <p className="text-[.68rem] text-muted">نظام إدارة الصالات الرياضية</p>
          </div>
        </div>

        <div className="max-w-md">
          <h2 className="text-3xl font-extrabold leading-snug">{title}</h2>
          <ul className="mt-6 space-y-3">
            {points.map((p) => (
              <li key={p} className="flex items-start gap-2.5 text-sm text-muted">
                <span className="mt-0.5 grid h-5 w-5 shrink-0 place-items-center rounded-full"
                  style={{ background: 'color-mix(in oklab,var(--accent) 18%,transparent)' }}>
                  <Check size={12} style={{ color: 'var(--accent)' }} />
                </span>
                {p}
              </li>
            ))}
          </ul>
        </div>

        <div className="flex items-center gap-2 text-[.7rem] text-muted">
          <ShieldCheck size={14} />
          كل بياناتك مشفّرة وتُحفظ على جهازك · يعمل بدون إنترنت
        </div>
      </div>
    </div>
  );
}

/* ────────────────────────────────────────────────────────────────── login ─── */
export function LoginScreen() {
  const { setBoot, toast } = useApp();
  const [email, setEmail] = useState('');
  const [password, setPassword] = useState('');
  const [busy, setBusy] = useState(false);
  const [err, setErr] = useState<string | null>(null);
  const [recoverOpen, setRecoverOpen] = useState(false);

  const submit = async (e: React.FormEvent) => {
    e.preventDefault();
    setBusy(true); setErr(null);
    try {
      const b = await api.login({ email, password });
      setBoot(b);
      toast('مرحبًا بعودتك 👋');
    } catch (e) {
      setErr((e as Error).message);
    } finally {
      setBusy(false);
    }
  };

  return (
    <div className="flex min-h-screen bg-bg text-ink">
      <div className="flex w-full flex-col justify-center px-5 py-10 sm:px-10 lg:w-[480px]">
        <div className="mx-auto w-full max-w-sm">
          <div className="mb-8 flex items-center gap-2.5 lg:hidden">
            <span className="grid h-10 w-10 place-items-center rounded-xl accent-grad text-[var(--accent-ink)]"><Dumbbell size={20} /></span>
            <span className="font-bold">GYM OS</span>
          </div>

          <h1 className="text-2xl font-extrabold">تسجيل الدخول</h1>
          <p className="mt-1.5 text-sm text-muted">أدخل بيانات حساب المالك للمتابعة.</p>

          <form onSubmit={submit} className="mt-7 space-y-4">
            <Field label="البريد الإلكتروني">
              <div className="relative">
                <Mail size={15} className="pointer-events-none absolute inset-y-0 end-3 my-auto text-muted" />
                <Input
                  type="email" required autoFocus autoComplete="username" dir="ltr"
                  className="pe-9 text-start" placeholder="owner@gym.dz"
                  value={email} onChange={(e) => setEmail(e.target.value)}
                />
              </div>
            </Field>

            <Field label="كلمة المرور">
              <div className="relative">
                <Lock size={15} className="pointer-events-none absolute inset-y-0 end-3 my-auto text-muted" />
                <Input
                  type="password" required autoComplete="current-password" dir="ltr"
                  className="pe-9 text-start" placeholder="••••••••"
                  value={password} onChange={(e) => setPassword(e.target.value)}
                />
              </div>
            </Field>

            {err && (
              <div className="rounded-lg border border-rose-500/30 bg-rose-500/10 px-3 py-2 text-[.8rem] text-rose-300">{err}</div>
            )}

            <Button type="submit" variant="primary" className="w-full" disabled={busy}>
              {busy ? <Loader2 size={16} className="animate-spin" /> : <ArrowLeft size={16} />}
              {busy ? 'جارٍ التحقق…' : 'دخول'}
            </Button>
          </form>

          <div className="mt-5 flex items-center justify-between text-[.78rem]">
            <button className="text-muted transition hover:text-ink" onClick={() => setRecoverOpen(true)}>
              نسيت كلمة المرور؟
            </button>
            <span className="flex items-center gap-1 text-[.7rem] text-muted">
              <ShieldCheck size={12} /> حساب واحد للمالك، بدون تسجيل جديد
            </span>
          </div>

          <p className="mt-8 text-center text-[.7rem] leading-relaxed text-muted">
            هل نقلت البرنامج إلى حاسوب آخر أو أعدت تثبيت النظام؟
            <br />
            استخدم «استعادة من Supabase» لاسترجاع كل بياناتك.
          </p>
        </div>
      </div>

      <BrandPanel
        title="صالتك تحت السيطرة، حتى بدون إنترنت."
        points={[
          'أعضاء، اشتراكات، مدفوعات وحضور — كل شيء على جهازك',
          'نسخ سحابي اختياري إلى Supabase عندما تريد',
          'موقع خاص بزبائنك يعرض الأيام المتبقية وحالة الفتح',
          'نسخ احتياطي واستعادة كاملة في دقيقة',
        ]}
      />

      <Modal open={recoverOpen} onClose={() => setRecoverOpen(false)} title="استعادة الوصول"
        subtitle="حساب المالك يُنشأ مرة واحدة فقط، لذلك الاستعادة تكون من نسخة سحابية أو ملف احتياطي">
        <div className="space-y-3 text-sm text-muted">
          <p className="flex gap-2"><Cloud size={16} className="mt-0.5 shrink-0" style={{ color: 'var(--accent)' }} />
            إذا كان لديك مشروع Supabase مرتبط سابقًا: افتح <b className="text-ink">الإعدادات ← السحابة</b> بعد الدخول بحساب Supabase، ثم «استعادة كاملة».
          </p>
          <p className="flex gap-2"><Database size={16} className="mt-0.5 shrink-0" style={{ color: 'var(--accent)' }} />
            إذا كان لديك ملف نسخة احتياطية (JSON): أعد تثبيت البرنامج، أنشئ حسابًا جديدًا بنفس الصالة، ثم استورد الملف من الإعدادات ← النسخ الاحتياطي.
          </p>
          <p className="flex gap-2"><KeyRound size={16} className="mt-0.5 shrink-0" style={{ color: 'var(--accent)' }} />
            لا توجد طريقة لإعادة تعيين كلمة مرور المالك محليًا بدون أحد الخيارين أعلاه — هذه حماية مقصودة.
          </p>
        </div>
      </Modal>
    </div>
  );
}

/* ───────────────────────────────────────────────────────────── onboarding ─── */
type Step = 'welcome' | 'register' | 'ready' | 'restore';

export function OnboardingScreen() {
  const { setBoot, toast } = useApp();
  const [step, setStep] = useState<Step>('welcome');
  const [busy, setBusy] = useState(false);
  const [err, setErr] = useState<string | null>(null);

  const [form, setForm] = useState({ fullName: '', gymName: '', city: '', email: '', password: '', confirm: '' });
  const [restore, setRestore] = useState({ url: '', anonKey: '', email: '', password: '' });
  const [sqlPath, setSqlPath] = useState<string | null>(null);

  const set = (k: keyof typeof form) => (e: React.ChangeEvent<HTMLInputElement>) =>
    setForm((f) => ({ ...f, [k]: e.target.value }));
  const setR = (k: keyof typeof restore) => (e: React.ChangeEvent<HTMLInputElement>) =>
    setRestore((f) => ({ ...f, [k]: e.target.value }));

  const register = async (e: React.FormEvent) => {
    e.preventDefault();
    if (form.password.length < 6) return setErr('كلمة المرور يجب أن تكون 6 أحرف على الأقل');
    if (form.password !== form.confirm) return setErr('كلمتا المرور غير متطابقتين');
    setBusy(true); setErr(null);
    try {
      const b = await api.registerOwner({
        fullName: form.fullName, gymName: form.gymName, email: form.email,
        password: form.password, city: form.city || undefined,
      });
      setBoot({ ...b, session: null });
      setStep('ready');
    } catch (e) {
      setErr((e as Error).message);
    } finally {
      setBusy(false);
    }
  };

  const doRestore = async (e: React.FormEvent) => {
    e.preventDefault();
    setBusy(true); setErr(null);
    try {
      await api.cloudSignIn({ ...restore, restore: true });
      toast('تم الاتصال — جارٍ استعادة البيانات');
      const b = await api.bootstrap();
      if (!b.session) {
        // A restored device still needs its local owner account, created from the
        // Supabase credentials the user just proved they own.
        await api.registerOwner({
          fullName: restore.email.split('@')[0], gymName: 'ناديي',
          email: restore.email, password: restore.password,
        });
      }
      const after = await api.bootstrap();
      setBoot(after);
      toast('تمت الاستعادة بنجاح');
    } catch (e) {
      setErr((e as Error).message);
    } finally {
      setBusy(false);
    }
  };

  const loadDemo = async () => {
    setBusy(true);
    try {
      const b = await api.loadDemo();
      setBoot(b);
      toast('تم تحميل بيانات تجريبية — استكشف كل الشاشات');
    } catch (e) {
      toast((e as Error).message, 'error');
    } finally {
      setBusy(false);
    }
  };

  const downloadSql = async () => {
    try {
      const path = await api.writeSqlFile();
      setSqlPath(path);
      toast('تم إنشاء ملف SQL الجاهز للنسخ في Supabase');
    } catch (e) {
      toast((e as Error).message, 'error');
    }
  };

  return (
    <div className="flex min-h-screen bg-bg text-ink">
      <div className="flex w-full flex-col justify-center px-5 py-10 sm:px-10 lg:w-[520px]">
        <div className="mx-auto w-full max-w-md">
          <div className="mb-7 flex items-center gap-2.5">
            <span className="grid h-11 w-11 place-items-center rounded-xl accent-grad text-[var(--accent-ink)]"><Dumbbell size={22} /></span>
            <div className="leading-tight">
              <p className="font-bold">GYM OS</p>
              <p className="text-[.68rem] text-muted">إعداد أول مرة · مرة واحدة فقط</p>
            </div>
          </div>

          {step === 'welcome' && (
            <div className="anim-in">
              <h1 className="text-[1.7rem] font-extrabold leading-snug">أهلًا بك 👋<br />لنُجهّز صالتك في دقيقة.</h1>
              <p className="mt-2 text-sm text-muted">
                سيتم إنشاء حساب المالك وقاعدة بيانات محلية على هذا الجهاز. بعد اليوم لن يظهر خيار «إنشاء حساب» مرة أخرى — فقط تسجيل الدخول.
              </p>

              <div className="mt-7 space-y-2.5">
                <button onClick={() => setStep('register')} className="card card-hover flex w-full items-center gap-3 p-4 text-start">
                  <span className="grid h-10 w-10 place-items-center rounded-xl" style={{ background: 'color-mix(in oklab,var(--accent) 16%,transparent)', color: 'var(--accent)' }}><Store size={18} /></span>
                  <span className="flex-1">
                    <span className="block font-semibold">إنشاء نادٍ جديد</span>
                    <span className="block text-[.74rem] text-muted">حساب المالك + قاعدة بيانات محلية جديدة</span>
                  </span>
                  <ArrowLeft size={16} className="text-muted" />
                </button>

                <button onClick={() => setStep('restore')} className="card card-hover flex w-full items-center gap-3 p-4 text-start">
                  <span className="grid h-10 w-10 place-items-center rounded-xl bg-panel2 text-sky-300"><Cloud size={18} /></span>
                  <span className="flex-1">
                    <span className="block font-semibold">لدي حساب من قبل</span>
                    <span className="block text-[.74rem] text-muted">استعادة كل البيانات من مشروع Supabase موجود</span>
                  </span>
                  <ArrowLeft size={16} className="text-muted" />
                </button>

                <button onClick={loadDemo} disabled={busy} className="w-full rounded-xl border border-dashed border-line px-4 py-3 text-start text-[.78rem] text-muted transition hover:border-[color-mix(in_oklab,var(--accent)_40%,var(--border))] hover:text-ink">
                  <Sparkles size={14} className="me-1.5 inline" />
                  تجربة البرنامج ببيانات جاهزة (بدون تعبئة أي شيء)
                </button>
              </div>
            </div>
          )}

          {step === 'register' && (
            <form onSubmit={register} className="anim-in space-y-3.5">
              <div className="mb-1 flex items-center justify-between">
                <h1 className="text-xl font-extrabold">حساب المالك والنادي</h1>
                <button type="button" onClick={() => setStep('welcome')} className="text-[.75rem] text-muted hover:text-ink">رجوع</button>
              </div>

              <Field label="اسم النادي أو الصالة">
                <div className="relative">
                  <Store size={15} className="pointer-events-none absolute inset-y-0 end-3 my-auto text-muted" />
                  <Input required className="pe-9" placeholder="نادي أطلس للحديد" value={form.gymName} onChange={set('gymName')} />
                </div>
              </Field>

              <div className="grid grid-cols-2 gap-3">
                <Field label="اسمك الكامل">
                  <Input required placeholder="محمد أمين" value={form.fullName} onChange={set('fullName')} />
                </Field>
                <Field label="المدينة (اختياري)">
                  <Input placeholder="تلمسان" value={form.city} onChange={set('city')} />
                </Field>
              </div>

              <Field label="بريد المالك" hint="يُستخدم لتسجيل الدخول محليًا ولـ Supabase لاحقًا">
                <div className="relative">
                  <Mail size={15} className="pointer-events-none absolute inset-y-0 end-3 my-auto text-muted" />
                  <Input required type="email" dir="ltr" className="pe-9 text-start" placeholder="owner@gym.dz" value={form.email} onChange={set('email')} />
                </div>
              </Field>

              <div className="grid grid-cols-2 gap-3">
                <Field label="كلمة المرور">
                  <Input required type="password" dir="ltr" placeholder="••••••••" value={form.password} onChange={set('password')} />
                </Field>
                <Field label="تأكيد كلمة المرور">
                  <Input required type="password" dir="ltr" placeholder="••••••••" value={form.confirm} onChange={set('confirm')} />
                </Field>
              </div>

              {err && <div className="rounded-lg border border-rose-500/30 bg-rose-500/10 px-3 py-2 text-[.8rem] text-rose-300">{err}</div>}

              <Button type="submit" variant="primary" className="w-full" disabled={busy}>
                {busy ? <Loader2 size={16} className="animate-spin" /> : <User size={16} />}
                {busy ? 'جارٍ الإنشاء…' : 'إنشاء الحساب وبدء الاستخدام'}
              </Button>
              <p className="text-center text-[.68rem] text-muted">
                تُخزَّن كلمة المرور مشفّرة (Argon2id) على جهازك فقط، ولا تُرسل لأي جهة.
              </p>
            </form>
          )}

          {step === 'ready' && (
            <div className="anim-in">
              <span className="grid h-12 w-12 place-items-center rounded-2xl" style={{ background: 'color-mix(in oklab,var(--accent) 18%,transparent)', color: 'var(--accent)' }}>
                <Check size={24} />
              </span>
              <h1 className="mt-4 text-[1.6rem] font-extrabold">تم إنشاء صالتك بنجاح!</h1>
              <p className="mt-2 text-sm text-muted">
                الخطوة المتبقية (اختيارية): ربط Supabase لتفعيل موقع الزبائن والنسخ السحابي.
                البرنامج يعمل بالكامل بدونها.
              </p>

              <Card className="mt-5 p-4">
                <div className="flex items-start gap-3">
                  <span className="grid h-9 w-9 shrink-0 place-items-center rounded-xl bg-panel2 text-sky-300"><Database size={16} /></span>
                  <div className="flex-1">
                    <p className="text-sm font-semibold">ملف SQL جاهز للنسخ</p>
                    <p className="mt-1 text-[.75rem] leading-relaxed text-muted">
                      يحتوي على كل الجداول، الصلاحيات، ودوال الموقع. الصقه في
                      <b className="text-ink"> Supabase ▸ SQL Editor </b> ثم اضغط Run.
                    </p>
                    <Button size="sm" className="mt-2" icon={<Download size={13} />} onClick={downloadSql}>
                      إنشاء الملف
                    </Button>
                    {sqlPath && <p className="mt-2 break-all rounded-md bg-panel2 px-2 py-1 text-[.68rem] text-muted">{sqlPath}</p>}
                  </div>
                </div>
              </Card>

              <Button
                variant="primary"
                className="mt-5 w-full"
                onClick={async () => {
                  const b = await api.bootstrap();
                  setBoot(b);
                }}
              >
                <ArrowLeft size={16} /> الدخول إلى لوحة التحكم
              </Button>
            </div>
          )}

          {step === 'restore' && (
            <form onSubmit={doRestore} className="anim-in space-y-3.5">
              <div className="mb-1 flex items-center justify-between">
                <h1 className="text-xl font-extrabold">استعادة من Supabase</h1>
                <button type="button" onClick={() => setStep('welcome')} className="text-[.75rem] text-muted hover:text-ink">رجوع</button>
              </div>
              <p className="rounded-lg border border-line bg-panel2 px-3 py-2 text-[.74rem] leading-relaxed text-muted">
                استخدم بيانات مشروعك القديم (نفس الرابط والمفتاح). إذا سجّلت الدخول من قبل، سيبقى الرابط محفوظًا ويظهر تلقائيًا.
              </p>

              <Field label="Project URL">
                <Input required dir="ltr" className="text-start" placeholder="https://xxxxxxxx.supabase.co" value={restore.url} onChange={setR('url')} />
              </Field>
              <Field label="anon public key">
                <Input required dir="ltr" className="text-start" placeholder="eyJhbGciOiJIUzI1NiIs…" value={restore.anonKey} onChange={setR('anonKey')} />
              </Field>
              <div className="grid grid-cols-2 gap-3">
                <Field label="بريد المالك">
                  <Input required type="email" dir="ltr" className="text-start" value={restore.email} onChange={setR('email')} />
                </Field>
                <Field label="كلمة المرور">
                  <Input required type="password" dir="ltr" className="text-start" value={restore.password} onChange={setR('password')} />
                </Field>
              </div>

              {err && <div className="rounded-lg border border-rose-500/30 bg-rose-500/10 px-3 py-2 text-[.8rem] text-rose-300">{err}</div>}

              <Button type="submit" variant="primary" className="w-full" disabled={busy}>
                {busy ? <Loader2 size={16} className="animate-spin" /> : <Cloud size={16} />}
                {busy ? 'جارٍ الاستعادة…' : 'الاتصال واستعادة البيانات'}
              </Button>
            </form>
          )}
        </div>
      </div>

      <BrandPanel
        title="صالتك جاهزة في دقيقة واحدة."
        points={[
          'قاعدة بيانات محلية سريعة (SQLite) تعمل بلا إنترنت',
          'حساب مالك واحد — لا يمكن إنشاء حساب ثانٍ',
          'ملف SQL جاهز للصق في Supabase بضغطة',
          'موقع زبائن يعرض الأيام المتبقية وحالة الفتح',
        ]}
      />
    </div>
  );
}
