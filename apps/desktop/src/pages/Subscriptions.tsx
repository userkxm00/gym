import { useState } from 'react';
import { BadgeCheck, CalendarClock, MessageCircle, RefreshCw } from 'lucide-react';
import { api } from '../lib/api';
import { daysBetween, fmtDate, fmtMoney, todayISO } from '../lib/format';
import { useAsync } from '../lib/hooks';
import { useApp } from '../store';
import type { SubStatus } from '../types';
import { Avatar, Badge, Button, Card, EmptyState, PageHeader, Segmented, Ring } from '../components/ui';
import { RenewModal } from './Members';

type Tab = 'all' | 'expiring' | 'expired' | 'frozen';

export function SubscriptionsPage() {
  const { gym, openMember, toast } = useApp();
  const [tab, setTab] = useState<Tab>('all');
  const [renewFor, setRenewFor] = useState<{ id: string; name: string } | null>(null);
  const currency = gym?.currency ?? 'DZD';
  const subs = useAsync(() => api.listSubscriptions('all'), []);
  const today = todayISO();

  const rows = (subs.data ?? [])
    .map((s) => ({ ...s, left: daysBetween(today, s.endDate) }))
    .filter((s) => {
      if (tab === 'all') return s.status !== 'cancelled';
      if (tab === 'expiring') return s.left >= 0 && s.left <= 7;
      if (tab === 'expired') return s.left < 0;
      return s.status === 'frozen';
    });

  const freeze = async (id: string, next: SubStatus) => {
    await api.setSubscriptionStatus(id, next);
    toast(next === 'frozen' ? 'تم التجميد' : 'تم الاستئناف');
    subs.reload();
  };

  return (
    <div className="anim-in">
      <PageHeader
        title="الاشتراكات"
        subtitle="تابع التجديدات، الجمّد الاشتراكات، ونبّه المتأخرين"
        actions={
          <Segmented<Tab>
            value={tab}
            onChange={setTab}
            options={[
              { value: 'all', label: 'الكل' },
              { value: 'expiring', label: 'تنتهي قريبًا' },
              { value: 'expired', label: 'منتهية' },
              { value: 'frozen', label: 'مجمّدة' },
            ]}
          />
        }
      />

      <Card className="overflow-hidden">
        {rows.length === 0 ? (
          <EmptyState icon={<BadgeCheck size={20} />} title="لا توجد اشتراكات في هذه القائمة" hint="غيّر الفلتر أو أضف اشتراكًا من صفحة الأعضاء." />
        ) : (
          <div className="divide-y divide-line">
            {rows.map((s) => (
              <div key={s.id} className="flex flex-wrap items-center gap-3 px-4 py-3">
                <Avatar name={s.memberName ?? '?'} size={36} />
                <button className="min-w-[120px] flex-1 text-start" onClick={() => openMember(s.memberId)}>
                  <span className="block truncate text-[.86rem] font-semibold">{s.memberName}</span>
                  <span className="block text-[.7rem] text-muted">{s.planName} · {fmtDate(s.startDate)} ← {fmtDate(s.endDate)}</span>
                </button>
                <span className="chip hidden sm:inline-flex">{fmtMoney(s.paidAmount, currency)}</span>
                <Ring value={Math.max(0, s.left)} max={Math.max(30, s.left + 30)} size={42}
                  label={s.left >= 0 ? `${s.left}ي` : '✕'} />
                <div className="flex items-center gap-1.5">
                  {s.status === 'frozen' ? <Badge tone="warn">مجمّد</Badge>
                    : s.left < 0 ? <Badge tone="bad">منتهي</Badge>
                    : s.left <= 7 ? <Badge tone="warn">ينتهي قريبًا</Badge>
                    : <Badge tone="good">نشط</Badge>}
                </div>
                <div className="flex gap-1.5">
                  {s.status === 'frozen'
                    ? <Button size="sm" icon={<RefreshCw size={13} />} onClick={() => freeze(s.id, 'active')}>استئناف</Button>
                    : <Button size="sm" icon={<CalendarClock size={13} />} onClick={() => freeze(s.id, 'frozen')}>تجميد</Button>}
                  <Button size="sm" variant="primary" onClick={() => setRenewFor({ id: s.memberId, name: s.memberName ?? '' })}>تجديد</Button>
                  <Button size="sm" icon={<MessageCircle size={13} />} onClick={() => {
                    const m = (subs.data ?? []).find((x) => x.id === s.id);
                    if (m) toast(`تم تجهيز رسالة تذكير لـ ${m.memberName}`);
                  }}>تنبيه</Button>
                </div>
              </div>
            ))}
          </div>
        )}
      </Card>

      {renewFor && (
        <RenewModal
          memberId={renewFor.id}
          memberName={renewFor.name}
          currency={currency}
          onClose={() => setRenewFor(null)}
          onDone={() => { setRenewFor(null); subs.reload(); }}
        />
      )}
    </div>
  );
}
