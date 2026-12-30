import { useMemo, useState } from 'react';
import {
  CalendarPlus, MessageCircle, Pause, Phone, Play, Plus, Search, ScanLine,
  Trash2, UserPlus, Users, RefreshCw, Printer,
} from 'lucide-react';
import { api } from '../lib/api';
import type { NewMemberInput } from '../lib/api';
import { daysBetween, fmtDate, fmtDateTime, fmtMoney, todayISO } from '../lib/format';
import { useAsync } from '../lib/hooks';
import { useApp } from '../store';
import type { Member, Plan } from '../types';
import {
  Avatar, Badge, Button, Card, EmptyState, Field, Input, Modal, PageHeader, Ring,
  Segmented, Select, Textarea,
} from '../components/ui';

type Filter = 'all' | 'active' | 'expiring' | 'expired';

export function MembersPage() {
  const { gym, refreshKey, openMemberId, openMember } = useApp();
  const [q, setQ] = useState('');
  const [filter, setFilter] = useState<Filter>('all');
  const [editing, setEditing] = useState<Partial<Member> | null>(null);
  const currency = gym?.currency ?? 'DZD';

  const members = useAsync(() => api.listMembers(q), [q]);
  const subs = useAsync(() => api.listSubscriptions('all'), []);

  const rows = useMemo(() => {
    const subByMember = new Map<string, { endDate: string; planName: string; status: string }>();
    (subs.data ?? []).forEach((s) => { if (!subByMember.has(s.memberId)) subByMember.set(s.memberId, s); });
    const today = todayISO();
    return (members.data ?? [])
      .map((m) => {
        const sub = subByMember.get(m.id) ?? null;
        const left = sub ? daysBetween(today, sub.endDate) : null;
        return { member: m, sub, left };
      })
      .filter((r) => {
        if (filter === 'all') return true;
        if (filter === 'active') return r.left !== null && r.left >= 0;
        if (filter === 'expiring') return r.left !== null && r.left >= 0 && r.left <= 7;
        return r.left !== null && r.left < 0;
      });
  }, [members.data, subs.data, filter, refreshKey]);

  return (
    <div className="anim-in">
      <PageHeader
        title="الأعضاء"
        subtitle={`${rows.length} عضو معروض`}
        actions={<Button variant="primary" icon={<UserPlus size={15} />} onClick={() => setEditing({})}>إضافة عضو</Button>}
      />

      <Card className="mb-3 flex flex-wrap items-center gap-2 p-3">
        <div className="relative min-w-[220px] flex-1">
          <Search size={15} className="pointer-events-none absolute inset-y-0 end-3 my-auto text-muted" />
          <Input className="pe-9" placeholder="ابحث بالاسم، الرمز أو الهاتف…" value={q} onChange={(e) => setQ(e.target.value)} />
        </div>
        <Segmented<Filter>
          value={filter}
          onChange={setFilter}
          options={[
            { value: 'all', label: 'الكل' },
            { value: 'active', label: 'نشط' },
            { value: 'expiring', label: 'ينتهي قريبًا' },
            { value: 'expired', label: 'منتهي' },
          ]}
        />
      </Card>

      <Card className="overflow-hidden">
        {members.loading && !members.data ? (
          <div className="p-10 text-center text-sm text-muted">جارٍ التحميل…</div>
        ) : rows.length === 0 ? (
          <EmptyState
            icon={<Users size={20} />}
            title="لا يوجد أعضاء بعد"
            hint="أضف أول عضو وابدأ بتسجيل الاشتراكات والحضور."
            action={<Button variant="primary" icon={<Plus size={14} />} onClick={() => setEditing({})}>إضافة عضو</Button>}
          />
        ) : (
          <div className="overflow-x-auto">
            <table className="w-full text-sm">
              <thead className="border-b border-line bg-panel2/60 text-[.72rem] uppercase tracking-wide text-muted">
                <tr>
                  <th className="px-4 py-2.5 text-start font-semibold">العضو</th>
                  <th className="px-4 py-2.5 text-start font-semibold">الهاتف</th>
                  <th className="hidden px-4 py-2.5 text-start font-semibold md:table-cell">العرض</th>
                  <th className="hidden px-4 py-2.5 text-start font-semibold sm:table-cell">ينتهي في</th>
                  <th className="px-4 py-2.5 text-start font-semibold">الحالة</th>
                  <th className="px-4 py-2.5" />
                </tr>
              </thead>
              <tbody className="divide-y divide-line">
                {rows.map(({ member, sub, left }) => (
                  <tr key={member.id} className="group transition hover:bg-panel2/50">
                    <td className="px-4 py-2.5">
                      <button className="flex items-center gap-2.5 text-start" onClick={() => openMember(member.id)}>
                        <Avatar name={member.fullName} url={member.photoUrl} size={34} />
                        <span>
                          <span className="block font-semibold leading-tight">{member.fullName}</span>
                          <span className="block font-mono text-[.68rem] text-muted">{member.code}</span>
                        </span>
                      </button>
                    </td>
                    <td className="px-4 py-2.5 text-[.8rem] text-muted" dir="ltr">{member.phone ?? '—'}</td>
                    <td className="hidden px-4 py-2.5 md:table-cell">
                      <span className="chip">{sub?.planName ?? 'بدون اشتراك'}</span>
                    </td>
                    <td className="hidden px-4 py-2.5 text-[.8rem] sm:table-cell">{sub ? fmtDate(sub.endDate) : '—'}</td>
                    <td className="px-4 py-2.5">
                      {left === null ? <Badge>لا يوجد</Badge>
                        : left < 0 ? <Badge tone="bad">منتهي منذ {Math.abs(left)}ي</Badge>
                        : left <= 7 ? <Badge tone="warn">باقٍ {left} يوم</Badge>
                        : <Badge tone="good">نشط · {left} يوم</Badge>}
                    </td>
                    <td className="px-4 py-2.5 text-end">
                      <button className="text-[.74rem] font-semibold text-muted transition group-hover:text-[var(--accent)]" onClick={() => openMember(member.id)}>
                        تفاصيل ←
                      </button>
                    </td>
                  </tr>
                ))}
              </tbody>
            </table>
          </div>
        )}
      </Card>

      {editing && (
        <MemberForm
          initial={editing}
          onClose={() => setEditing(null)}
          onSaved={() => { setEditing(null); members.reload(); }}
        />
      )}

      {openMemberId && (
        <MemberDrawer id={openMemberId} currency={currency} onClose={() => openMember(null)} />
      )}
    </div>
  );
}

/* ────────────────────────────────────────────────────────────── member form ── */
function MemberForm({ initial, onClose, onSaved }: { initial: Partial<Member>; onClose: () => void; onSaved: () => void }) {
  const { toast } = useApp();
  const [form, setForm] = useState<NewMemberInput>({
    id: initial.id,
    code: initial.code ?? '',
    fullName: initial.fullName ?? '',
    phone: initial.phone ?? '',
    email: initial.email ?? '',
    gender: initial.gender ?? undefined,
    birthDate: initial.birthDate ?? '',
    goal: initial.goal ?? '',
    notes: initial.notes ?? '',
  });
  const [busy, setBusy] = useState(false);
  const upd = (k: keyof NewMemberInput) => (e: React.ChangeEvent<HTMLInputElement | HTMLTextAreaElement | HTMLSelectElement>) =>
    setForm((f) => ({ ...f, [k]: e.target.value }));

  const save = async (e: React.FormEvent) => {
    e.preventDefault();
    setBusy(true);
    try {
      await api.saveMember({
        ...form,
        phone: form.phone || null,
        email: form.email || null,
        birthDate: form.birthDate || null,
        goal: form.goal || null,
        notes: form.notes || null,
      });
      toast(initial.id ? 'تم تحديث بيانات العضو' : 'تمت إضافة العضو');
      onSaved();
    } catch (e) {
      toast((e as Error).message, 'error');
    } finally {
      setBusy(false);
    }
  };

  return (
    <Modal
      open
      onClose={onClose}
      title={initial.id ? 'تعديل بيانات العضو' : 'عضو جديد'}
      subtitle={initial.id ? initial.code : 'سيُولَّد رمز العضو تلقائيًا'}
      footer={
        <>
          <Button onClick={onClose}>إلغاء</Button>
          <Button variant="primary" onClick={save as unknown as () => void} disabled={busy}>
            {busy ? 'جارٍ الحفظ…' : 'حفظ'}
          </Button>
        </>
      }
    >
      <form onSubmit={save} className="grid grid-cols-1 gap-3 sm:grid-cols-2">
        <Field label="الاسم الكامل" className="sm:col-span-2">
          <Input required value={form.fullName} onChange={upd('fullName')} placeholder="محمد أمين بن علي" />
        </Field>
        <Field label="رقم الهاتف">
          <Input dir="ltr" className="text-start" value={form.phone ?? ''} onChange={upd('phone')} placeholder="0550 12 34 56" />
        </Field>
        <Field label="البريد الإلكتروني">
          <Input dir="ltr" className="text-start" type="email" value={form.email ?? ''} onChange={upd('email')} placeholder="member@mail.com" />
        </Field>
        <Field label="الجنس">
          <Select value={form.gender ?? ''} onChange={upd('gender')}>
            <option value="">—</option>
            <option value="male">ذكر</option>
            <option value="female">أنثى</option>
            <option value="other">آخر</option>
          </Select>
        </Field>
        <Field label="تاريخ الميلاد">
          <Input type="date" value={form.birthDate ?? ''} onChange={upd('birthDate')} />
        </Field>
        <Field label="الهدف" className="sm:col-span-2">
          <Input value={form.goal ?? ''} onChange={upd('goal')} placeholder="إنقاص الوزن / تضخيم / لياقة" />
        </Field>
        <Field label="ملاحظات" className="sm:col-span-2">
          <Textarea rows={2} value={form.notes ?? ''} onChange={upd('notes')} placeholder="إصابات، حساسية، ملاحظات إدارية…" />
        </Field>
      </form>
    </Modal>
  );
}

/* ───────────────────────────────────────────────────────────── member drawer ── */
function MemberDrawer({ id, currency, onClose }: { id: string; currency: string; onClose: () => void }) {
  const { toast, bump } = useApp();
  const [tab, setTab] = useState<'overview' | 'payments' | 'attendance'>('overview');
  const [renewOpen, setRenewOpen] = useState(false);
  const [payOpen, setPayOpen] = useState(false);
  const profile = useAsync(() => api.memberProfile(id), [id]);

  const p = profile.data;
  const sub = p?.subscription ?? null;
  const left = sub ? daysBetween(todayISO(), sub.endDate) : null;

  const quickCheckin = async () => {
    const res = await api.checkIn(id);
    if (res.ok) toast(res.reason === 'already_today' ? 'تم التسجيل (سُجّل مسبقًا اليوم)' : 'تم تسجيل الحضور ✓');
    else toast(
      res.reason === 'expired' ? 'الاشتراك منتهٍ — يلزم التجديد'
        : res.reason === 'frozen' ? 'الاشتراك مجمّد'
        : 'لا يوجد اشتراك نشط', 'error',
    );
    profile.reload();
    bump();
  };

  const toggleFreeze = async () => {
    if (!sub) return;
    await api.setSubscriptionStatus(sub.id, sub.status === 'frozen' ? 'active' : 'frozen');
    toast(sub.status === 'frozen' ? 'تم استئناف الاشتراك' : 'تم تجميد الاشتراك');
    profile.reload();
    bump();
  };

  const remove = async () => {
    if (!window.confirm('حذف العضو وكل اشتراكاته؟ لا يمكن التراجع.')) return;
    await api.deleteMember(id);
    toast('تم حذف العضو');
    bump();
    onClose();
  };

  const whatsapp = () => {
    if (!p?.member.phone) return toast('لا يوجد رقم هاتف', 'error');
    const digits = p.member.phone.replace(/\D/g, '').replace(/^0/, '213');
    const text = encodeURIComponent(`مرحبًا ${p.member.fullName} 👋\n${left !== null && left >= 0 ? `اشتراكك باقٍ ${left} يوم.` : 'اشتراكك منتهٍ، ننتظرك للتجديد!'}`);
    window.open(`https://wa.me/${digits}?text=${text}`, '_blank');
  };

  return (
    <Modal open onClose={onClose} title={p?.member.fullName ?? 'العضو'} subtitle={p ? `${p.member.code} · ${p.member.phone ?? 'بدون هاتف'}` : ''} width="max-w-2xl">
      {!p ? (
        <div className="py-10 text-center text-sm text-muted">جارٍ التحميل…</div>
      ) : (
        <div className="space-y-4">
          <div className="flex flex-wrap items-center gap-3 rounded-xl border border-line bg-panel2 p-3">
            <Avatar name={p.member.fullName} url={p.member.photoUrl} size={52} />
            <div className="min-w-0 flex-1">
              <p className="font-semibold">{p.member.fullName}</p>
              <p className="text-[.72rem] text-muted">عضو منذ {fmtDate(p.member.createdAt)} {p.member.goal ? `· ${p.member.goal}` : ''}</p>
            </div>
            {sub ? (
              <Ring value={Math.max(0, left ?? 0)} max={Math.max(30, daysBetween(sub.startDate, sub.endDate))} size={56}
                label={left !== null && left >= 0 ? `${left}ي` : 'منتهي'} />
            ) : <Badge>لا اشتراك</Badge>}
          </div>

          <div className="flex flex-wrap gap-2">
            <Button variant="primary" size="sm" icon={<CalendarPlus size={14} />} onClick={() => setRenewOpen(true)}>تجديد / اشتراك</Button>
            <Button size="sm" icon={<ScanLine size={14} />} onClick={quickCheckin}>حضور</Button>
            <Button size="sm" icon={<RefreshCw size={14} />} onClick={() => setPayOpen(true)}>دفعة</Button>
            {sub && (
              <Button size="sm" icon={sub.status === 'frozen' ? <Play size={14} /> : <Pause size={14} />} onClick={toggleFreeze}>
                {sub.status === 'frozen' ? 'استئناف' : 'تجميد'}
              </Button>
            )}
            <Button size="sm" icon={<MessageCircle size={14} />} onClick={whatsapp}>واتساب</Button>
            <Button size="sm" icon={<Printer size={14} />} onClick={() => window.print()}>بطاقة</Button>
            <Button size="sm" variant="danger" icon={<Trash2 size={14} />} onClick={remove}>حذف</Button>
          </div>

          <div className="flex gap-1 border-b border-line">
            {([['overview', 'نظرة عامة'], ['payments', 'المدفوعات'], ['attendance', 'الحضور']] as const).map(([k, label]) => (
              <button
                key={k}
                onClick={() => setTab(k)}
                className="relative px-3 py-2 text-[.8rem] font-semibold transition"
                style={{ color: tab === k ? 'var(--text)' : 'var(--muted)' }}
              >
                {label}
                {tab === k && <span className="absolute inset-x-2 -bottom-px h-0.5 rounded-full" style={{ background: 'var(--accent)' }} />}
              </button>
            ))}
          </div>

          {tab === 'overview' && (
            <div className="space-y-3">
              {sub ? (
                <div className="grid grid-cols-2 gap-2 sm:grid-cols-4">
                  {[
                    ['العرض', sub.planName],
                    ['البداية', fmtDate(sub.startDate)],
                    ['النهاية', fmtDate(sub.endDate)],
                    ['المدفوع', fmtMoney(sub.paidAmount, currency)],
                  ].map(([k, v]) => (
                    <div key={k} className="rounded-lg border border-line bg-panel2 p-2.5">
                      <p className="text-[.66rem] text-muted">{k}</p>
                      <p className="num mt-0.5 truncate text-[.82rem] font-semibold">{v}</p>
                    </div>
                  ))}
                </div>
              ) : (
                <p className="rounded-lg border border-dashed border-line px-3 py-6 text-center text-sm text-muted">
                  لا يوجد اشتراك — استخدم «تجديد / اشتراك» لإنشاء واحد.
                </p>
              )}

              <div>
                <p className="mb-1.5 text-[.76rem] font-semibold text-muted">سجل الاشتراكات</p>
                <div className="divide-y divide-line overflow-hidden rounded-lg border border-line">
                  {p.history.length === 0 && <p className="px-3 py-4 text-center text-[.78rem] text-muted">فارغ</p>}
                  {p.history.map((h) => (
                    <div key={h.id} className="flex items-center justify-between gap-2 px-3 py-2 text-[.78rem]">
                      <span className="font-medium">{h.planName}</span>
                      <span className="text-muted">{fmtDate(h.startDate)} ← {fmtDate(h.endDate)}</span>
                      <Badge tone={h.status === 'active' ? 'good' : h.status === 'frozen' ? 'warn' : 'neutral'}>
                        {h.status === 'active' ? 'نشط' : h.status === 'frozen' ? 'مجمّد' : h.status === 'expired' ? 'منتهٍ' : 'ملغى'}
                      </Badge>
                    </div>
                  ))}
                </div>
              </div>

              {p.member.notes && (
                <div className="rounded-lg border border-line bg-panel2 p-3 text-[.78rem] text-muted">
                  <span className="font-semibold text-ink">ملاحظات: </span>{p.member.notes}
                </div>
              )}
            </div>
          )}

          {tab === 'payments' && (
            <div className="divide-y divide-line overflow-hidden rounded-lg border border-line">
              {p.payments.length === 0 && <p className="px-3 py-6 text-center text-[.78rem] text-muted">لا توجد مدفوعات</p>}
              {p.payments.map((pay) => (
                <div key={pay.id} className="flex items-center justify-between gap-2 px-3 py-2 text-[.78rem]">
                  <span className="text-muted">{fmtDateTime(pay.paidAt)}</span>
                  <span className="chip">{pay.method === 'cash' ? 'نقدًا' : pay.method === 'card' ? 'بطاقة' : pay.method === 'transfer' ? 'تحويل' : 'أخرى'}</span>
                  <span className="num font-bold" style={{ color: 'var(--accent)' }}>{fmtMoney(pay.amount, currency)}</span>
                </div>
              ))}
            </div>
          )}

          {tab === 'attendance' && (
            <div className="divide-y divide-line overflow-hidden rounded-lg border border-line">
              {p.checkins.length === 0 && <p className="px-3 py-6 text-center text-[.78rem] text-muted">لا يوجد حضور مسجّل</p>}
              {p.checkins.map((c) => (
                <div key={c.id} className="flex items-center justify-between gap-2 px-3 py-2 text-[.78rem]">
                  <span>{fmtDate(c.at)}</span>
                  <span className="text-muted">{fmtDateTime(c.at).split(' · ')[1]}</span>
                  <Badge tone="info">{c.source === 'qr' ? 'QR' : c.source === 'kiosk' ? 'كشك' : 'يدوي'}</Badge>
                </div>
              ))}
            </div>
          )}
        </div>
      )}

      {renewOpen && p && (
        <RenewModal
          memberId={p.member.id}
          memberName={p.member.fullName}
          currency={currency}
          onClose={() => setRenewOpen(false)}
          onDone={() => { setRenewOpen(false); profile.reload(); bump(); }}
        />
      )}

      {payOpen && (
        <QuickPaymentModal
          memberId={p?.member.id ?? null}
          currency={currency}
          onClose={() => setPayOpen(false)}
          onDone={() => { setPayOpen(false); profile.reload(); bump(); }}
        />
      )}
    </Modal>
  );
}

/* ─────────────────────────────────────────────────────────────── renew modal ── */
export function RenewModal({ memberId, memberName, currency, onClose, onDone }: {
  memberId: string; memberName: string; currency: string; onClose: () => void; onDone: () => void;
}) {
  const { toast } = useApp();
  const plans = useAsync(() => api.listPlans(), []);
  const [planId, setPlanId] = useState<string>('');
  const [startDate, setStartDate] = useState(todayISO());
  const [discount, setDiscount] = useState('0');
  const [method, setMethod] = useState<'cash' | 'card' | 'transfer' | 'other'>('cash');
  const [busy, setBusy] = useState(false);

  const plan: Plan | undefined = (plans.data ?? []).find((x) => x.id === planId) ?? plans.data?.[0];
  const total = Math.max(0, (plan?.price ?? 0) - Number(discount || 0));

  const submit = async () => {
    setBusy(true);
    try {
      await api.createSubscription({
        memberId, planId: plan?.id ?? null, startDate,
        price: plan?.price ?? 0, discount: Number(discount || 0), method,
      });
      toast('تم إنشاء الاشتراك وتسجيل الدفعة');
      onDone();
    } catch (e) {
      toast((e as Error).message, 'error');
    } finally {
      setBusy(false);
    }
  };

  return (
    <Modal open onClose={onClose} title="تجديد الاشتراك" subtitle={memberName}
      footer={<><Button onClick={onClose}>إلغاء</Button><Button variant="primary" onClick={submit} disabled={busy || !plan}>{busy ? 'جارٍ…' : 'تأكيد'}</Button></>}>
      <div className="space-y-3">
        <Field label="العرض">
          <Select value={plan?.id ?? ''} onChange={(e) => setPlanId(e.target.value)}>
            {(plans.data ?? []).map((pl) => (
              <option key={pl.id} value={pl.id}>{pl.name} — {fmtMoney(pl.price, currency)} · {pl.durationDays} يوم</option>
            ))}
          </Select>
        </Field>
        <div className="grid grid-cols-2 gap-3">
          <Field label="تاريخ البداية">
            <Input type="date" value={startDate} onChange={(e) => setStartDate(e.target.value)} />
          </Field>
          <Field label="خصم">
            <Input type="number" min={0} value={discount} onChange={(e) => setDiscount(e.target.value)} />
          </Field>
        </div>
        <Field label="طريقة الدفع">
          <Select value={method} onChange={(e) => setMethod(e.target.value as typeof method)}>
            <option value="cash">نقدًا</option>
            <option value="card">بطاقة</option>
            <option value="transfer">تحويل</option>
            <option value="other">أخرى</option>
          </Select>
        </Field>
        <div className="flex items-center justify-between rounded-xl border border-line bg-panel2 px-3 py-2.5">
          <span className="text-[.78rem] text-muted">المبلغ المستحق</span>
          <span className="num text-lg font-bold" style={{ color: 'var(--accent)' }}>{fmtMoney(total, currency)}</span>
        </div>
      </div>
    </Modal>
  );
}

export function QuickPaymentModal({ memberId, currency, onClose, onDone }: {
  memberId: string | null; currency: string; onClose: () => void; onDone: () => void;
}) {
  const { toast } = useApp();
  const members = useAsync(() => api.listMembers(''), []);
  const [amount, setAmount] = useState('');
  const [method, setMethod] = useState<'cash' | 'card' | 'transfer' | 'other'>('cash');
  const [note, setNote] = useState('');
  const [busy, setBusy] = useState(false);

  const submit = async () => {
    setBusy(true);
    try {
      await api.addPayment({ memberId, amount: Number(amount), method, note: note || null });
      toast('تم تسجيل الدفعة');
      onDone();
    } catch (e) {
      toast((e as Error).message, 'error');
    } finally {
      setBusy(false);
    }
  };

  return (
    <Modal open onClose={onClose} title="تسجيل دفعة" subtitle="نقدًا، بطاقة أو تحويل"
      footer={<><Button onClick={onClose}>إلغاء</Button><Button variant="primary" onClick={submit} disabled={busy || !amount}>{busy ? 'جارٍ…' : 'تسجيل'}</Button></>}>
      <div className="space-y-3">
        {!memberId && (
          <Field label="العضو">
            <Select id="pay-member">
              {(members.data ?? []).map((m) => <option key={m.id} value={m.id}>{m.fullName} · {m.code}</option>)}
            </Select>
            <p className="mt-1 text-[.68rem] text-muted">اختياري — يمكن ترك الدفعة بدون عضو من صفحة الصندوق.</p>
          </Field>
        )}
        <Field label={`المبلغ (${currency})`}>
          <Input type="number" min={0} value={amount} onChange={(e) => setAmount(e.target.value)} placeholder="3000" />
        </Field>
        <Field label="طريقة الدفع">
          <Select value={method} onChange={(e) => setMethod(e.target.value as typeof method)}>
            <option value="cash">نقدًا</option>
            <option value="card">بطاقة</option>
            <option value="transfer">تحويل</option>
            <option value="other">أخرى</option>
          </Select>
        </Field>
        <Field label="ملاحظة">
          <Input value={note} onChange={(e) => setNote(e.target.value)} placeholder="تجديد شهري…" />
        </Field>
        <p className="flex items-center gap-1.5 text-[.7rem] text-muted"><Phone size={12} /> تُسجَّل باسم المستخدم الحالي وتظهر في الصندوق اليومي.</p>
      </div>
    </Modal>
  );
}
