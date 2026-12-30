import {
  ArrowUpRight, CalendarClock, CheckCircle2, MessageCircle, Plus, ScanLine,
  TrendingUp, Users, Wallet, AlertTriangle, Cloud,
} from 'lucide-react';
import { api } from '../lib/api';
import { daysBetween, fmtMoney, fmtTime, todayISO } from '../lib/format';
import { useAsync } from '../lib/hooks';
import { useApp } from '../store';
import { BarChart, Button, Card, EmptyState, PageHeader, Ring, StatCard, Badge, Avatar } from '../components/ui';

export function DashboardPage() {
  const { gym, go, openMember, toast } = useApp();
  const stats = useAsync(() => api.stats());
  const s = stats.data;
  const currency = gym?.currency ?? 'DZD';

  const whatsapp = (phone: string | null, name: string, daysLeft: number) => {
    const digits = (phone ?? '').replace(/\D/g, '').replace(/^0/, '213');
    const text = encodeURIComponent(
      `مرحبًا ${name} 👋\nاشتراكك في ${gym?.name ?? 'النادي'} ينتهي بعد ${daysLeft} يوم. جدّد الآن لمواصلة التمرين 💪`,
    );
    if (!digits) return toast('لا يوجد رقم هاتف لهذا العضو', 'error');
    window.open(`https://wa.me/${digits}?text=${text}`, '_blank');
  };

  const totalRevenue = s ? s.revenueSeries.reduce((a, p) => a + p.value, 0) : 0;

  return (
    <div className="anim-in">
      <PageHeader
        title="لوحة التحكم"
        subtitle="نظرة سريعة على صالتك اليوم"
        actions={
          <>
            <Button icon={<Plus size={15} />} variant="primary" onClick={() => go('members')}>عضو جديد</Button>
            <Button icon={<ScanLine size={15} />} onClick={() => go('checkin')}>تسجيل حضور</Button>
          </>
        }
      />

      <div className="grid grid-cols-1 gap-3 sm:grid-cols-2 xl:grid-cols-4">
        <StatCard
          label="أعضاء نشطون"
          value={String(s?.activeMembers ?? '—')}
          hint={`${s?.totalMembers ?? 0} عضو إجمالًا`}
          icon={<Users size={17} />}
        />
        <StatCard
          label="ينتهي خلال 7 أيام"
          value={String(s?.expiring7 ?? '—')}
          hint={`${s?.expired ?? 0} اشتراك منتهٍ`}
          icon={<CalendarClock size={17} />}
          tone="amber"
        />
        <StatCard
          label="مداخيل هذا الشهر"
          value={fmtMoney(s?.monthRevenue ?? 0, currency)}
          hint={`اليوم: ${fmtMoney(s?.dayRevenue ?? 0, currency)}`}
          icon={<Wallet size={17} />}
          tone="sky"
        />
        <StatCard
          label="حضور اليوم"
          value={String(s?.todayCheckins ?? '—')}
          hint="تسجيلات دخول"
          icon={<ScanLine size={17} />}
        />
      </div>

      <div className="mt-3 grid grid-cols-1 gap-3 xl:grid-cols-3">
        <Card className="p-5 xl:col-span-2">
          <div className="mb-4 flex flex-wrap items-start justify-between gap-2">
            <div>
              <p className="text-sm font-semibold">المداخيل — آخر 6 أشهر</p>
              <p className="num mt-1 text-2xl font-bold">{fmtMoney(totalRevenue, currency)}</p>
            </div>
            <Badge tone="accent"><TrendingUp size={12} /> إجمالي الفترة</Badge>
          </div>
          <BarChart
            data={s?.revenueSeries ?? []}
            height={170}
            format={(v) => fmtMoney(v, currency)}
          />
        </Card>

        <Card className="p-5">
          <p className="mb-3 text-sm font-semibold">حضور آخر 7 أيام</p>
          <BarChart data={s?.attendanceSeries ?? []} height={120} />
          <div className="mt-4 space-y-2 border-t border-line pt-3">
            {s?.planMix.slice(0, 4).map((p) => {
              const total = s.planMix.reduce((a, x) => a + x.count, 0) || 1;
              return (
                <div key={p.name} className="flex items-center gap-2 text-[.76rem]">
                  <span className="h-2 w-2 rounded-full" style={{ background: p.color }} />
                  <span className="flex-1 truncate text-muted">{p.name}</span>
                  <span className="num font-semibold">{p.count}</span>
                  <span className="w-10 text-end text-[.68rem] text-muted">{Math.round((p.count / total) * 100)}%</span>
                </div>
              );
            })}
          </div>
        </Card>
      </div>

      <div className="mt-3 grid grid-cols-1 gap-3 xl:grid-cols-3">
        {/* expiring */}
        <Card className="xl:col-span-2">
          <div className="flex items-center justify-between border-b border-line px-5 py-3.5">
            <p className="flex items-center gap-2 text-sm font-semibold">
              <AlertTriangle size={15} className="text-amber-400" /> اشتراكات تنتهي قريبًا
            </p>
            <button onClick={() => go('subscriptions')} className="flex items-center gap-1 text-[.74rem] text-muted hover:text-ink">
              الكل <ArrowUpRight size={13} />
            </button>
          </div>
          {s?.expiringList.length ? (
            <div className="divide-y divide-line">
              {s.expiringList.map((m) => (
                <div key={m.memberId} className="flex items-center gap-3 px-5 py-2.5">
                  <Avatar name={m.memberName} size={34} />
                  <button className="min-w-0 flex-1 text-start" onClick={() => openMember(m.memberId)}>
                    <span className="block truncate text-[.84rem] font-semibold">{m.memberName}</span>
                    <span className="block text-[.7rem] text-muted">ينتهي في {m.endDate}</span>
                  </button>
                  <Ring value={m.daysLeft} max={7} size={44} label={`${m.daysLeft}ي`} />
                  <Button size="sm" onClick={() => whatsapp(m.phone, m.memberName, m.daysLeft)} icon={<MessageCircle size={13} />}>
                    تذكير
                  </Button>
                </div>
              ))}
            </div>
          ) : (
            <EmptyState icon={<CheckCircle2 size={20} />} title="لا توجد اشتراكات على وشك الانتهاء" hint="كل شيء تحت السيطرة 👌" />
          )}
        </Card>

        {/* side column */}
        <div className="space-y-3">
          <Card className="p-5">
            <div className="mb-3 flex items-center justify-between">
              <p className="text-sm font-semibold">موقع الزبائن</p>
              <Badge tone={gym?.portalEnabled ? 'good' : 'neutral'}>
                {gym?.portalEnabled ? 'مفعّل' : 'متوقف'}
              </Badge>
            </div>
            <p className="text-[.76rem] leading-relaxed text-muted">
              يعرض حالة النادي (مفتوح/مغلق)، التوقيت، الأيام المتبقية لكل مشترك وحتى الإعلانات.
            </p>
            <div className="mt-3 flex items-center gap-2 rounded-lg border border-line bg-panel2 px-2.5 py-2 text-[.7rem] text-muted">
              <Cloud size={13} /> slug: <span className="font-mono text-ink">{gym?.slug}</span>
            </div>
            <Button className="mt-3 w-full" size="sm" onClick={() => go('settings')}>إدارة الموقع والربط</Button>
          </Card>

          <Card>
            <div className="border-b border-line px-5 py-3.5">
              <p className="text-sm font-semibold">آخر المدفوعات</p>
            </div>
            <div className="divide-y divide-line">
              {(s?.recentPayments ?? []).map((p) => (
                <div key={p.id} className="flex items-center justify-between gap-2 px-5 py-2.5">
                  <div className="min-w-0">
                    <p className="truncate text-[.8rem] font-medium">{p.memberName ?? 'عضو'}</p>
                    <p className="text-[.68rem] text-muted">{fmtTime(p.paidAt)} · {p.method === 'cash' ? 'نقدًا' : p.method === 'card' ? 'بطاقة' : p.method === 'transfer' ? 'تحويل' : 'أخرى'}</p>
                  </div>
                  <span className="num text-[.82rem] font-bold" style={{ color: 'var(--accent)' }}>+{fmtMoney(p.amount, currency)}</span>
                </div>
              ))}
              {!s?.recentPayments.length && <p className="px-5 py-6 text-center text-[.78rem] text-muted">لا توجد مدفوعات بعد</p>}
            </div>
          </Card>
        </div>
      </div>

      <p className="mt-4 text-center text-[.68rem] text-muted">
        الأرقام محدّثة حتى {fmtTime(new Date().toISOString())} · {daysBetween(todayISO(), todayISO()) === 0 ? 'الوضع المحلي (Offline)' : ''}
      </p>
    </div>
  );
}
