import { useEffect, useRef, useState } from 'react';
import { CheckCircle2, ScanLine, Search, TriangleAlert, UserCheck, XCircle } from 'lucide-react';
import { api } from '../lib/api';
import { avatarHue, fmtTime, initials, todayISO } from '../lib/format';
import { useAsync } from '../lib/hooks';
import { useApp } from '../store';
import type { CheckinResult } from '../types';
import { Badge, Button, Card, Input, PageHeader } from '../components/ui';

export function CheckinPage() {
  const { toast, bump } = useApp();
  const [q, setQ] = useState('');
  const [result, setResult] = useState<CheckinResult | null>(null);
  const inputRef = useRef<HTMLInputElement>(null);
  const members = useAsync(() => api.listMembers(q), [q]);
  const today = useAsync(() => api.listCheckins(), []);

  useEffect(() => {
    inputRef.current?.focus();
  }, []);

  const doCheck = async (memberId: string) => {
    const res = await api.checkIn(memberId);
    setResult(res);
    if (res.ok) {
      toast(res.reason === 'already_today' ? `${res.member?.fullName} سُجّل مسبقًا اليوم` : `أهلًا ${res.member?.fullName} 💪`);
    } else {
      toast(
        res.reason === 'expired' ? 'الاشتراك منتهٍ — وجّهه للتجديد'
          : res.reason === 'frozen' ? 'الاشتراك مجمّد'
          : res.reason === 'not_found' ? 'العضو غير موجود'
          : 'لا يوجد اشتراك', 'error',
      );
    }
    today.reload();
    bump();
  };

  const onSubmit = (e: React.FormEvent) => {
    e.preventDefault();
    const term = q.trim().toLowerCase();
    if (!term) return;
    const exact = (members.data ?? []).find((m) => m.code.toLowerCase() === term);
    if (exact) { doCheck(exact.id); setQ(''); }
    else if ((members.data ?? []).length === 1) { doCheck(members.data![0].id); setQ(''); }
  };

  return (
    <div className="anim-in">
      <PageHeader title="تسجيل الحضور" subtitle="اكتب اسم العضو أو رمز البطاقة ثم Enter — يعمل أيضًا مع قارئ QR/باركود" />

      <div className="grid grid-cols-1 gap-3 xl:grid-cols-3">
        <div className="space-y-3 xl:col-span-2">
          <Card className="p-4">
            <form onSubmit={onSubmit} className="flex gap-2">
              <div className="relative flex-1">
                <Search size={17} className="pointer-events-none absolute inset-y-0 end-3 my-auto text-muted" />
                <Input
                  ref={inputRef}
                  className="pe-10 py-3 text-base"
                  placeholder="اسم العضو / M-001 …"
                  value={q}
                  onChange={(e) => setQ(e.target.value)}
                />
              </div>
              <Button type="submit" variant="primary" icon={<ScanLine size={16} />}>تسجيل</Button>
            </form>
          </Card>

          {result && (
            <Card className="anim-pop p-4"
              style={{ borderColor: result.ok ? 'color-mix(in oklab,var(--accent) 45%,var(--border))' : 'rgb(244 63 94 / .45)' }}>
              <div className="flex items-center gap-3">
                <span className="grid h-11 w-11 place-items-center rounded-xl"
                  style={{ background: result.ok ? 'color-mix(in oklab,var(--accent) 16%,transparent)' : 'rgb(244 63 94 / .14)' }}>
                  {result.ok ? <CheckCircle2 size={20} style={{ color: 'var(--accent)' }} /> : <XCircle size={20} className="text-rose-400" />}
                </span>
                <div className="min-w-0 flex-1">
                  <p className="font-semibold">{result.member?.fullName ?? 'عضو غير معروف'}</p>
                  <p className="text-[.74rem] text-muted">
                    {result.ok
                      ? `باقٍ ${result.daysLeft ?? 0} يوم · ${result.subscription?.planName ?? ''}`
                      : result.reason === 'expired' ? 'انتهى الاشتراك — يلزم التجديد'
                      : result.reason === 'frozen' ? 'الاشتراك مجمّد مؤقتًا'
                      : result.reason === 'no_subscription' ? 'لا يوجد اشتراك مسجّل'
                      : 'تحقق من البيانات'}
                  </p>
                </div>
                {result.subscription && <Badge tone={result.ok ? 'good' : 'bad'}>{result.subscription.planName}</Badge>}
              </div>
            </Card>
          )}

          <Card className="overflow-hidden">
            <div className="border-b border-line px-4 py-3 text-sm font-semibold">نتائج البحث</div>
            <div className="max-h-[420px] divide-y divide-line overflow-y-auto">
              {(members.data ?? []).slice(0, 30).map((m) => (
                <button key={m.id} onClick={() => doCheck(m.id)}
                  className="flex w-full items-center gap-3 px-4 py-2.5 text-start transition hover:bg-panel2">
                  <span className="grid h-9 w-9 place-items-center rounded-full text-[.7rem] font-bold"
                    style={{ background: `color-mix(in oklab, hsl(${avatarHue(m.fullName)} 70% 50%) 20%, var(--panel-2))`, color: `hsl(${avatarHue(m.fullName)} 75% 72%)` }}>
                    {initials(m.fullName)}
                  </span>
                  <span className="min-w-0 flex-1">
                    <span className="block truncate text-[.84rem] font-medium">{m.fullName}</span>
                    <span className="block font-mono text-[.68rem] text-muted">{m.code}</span>
                  </span>
                  <UserCheck size={16} className="text-muted" />
                </button>
              ))}
              {!members.data?.length && <p className="px-4 py-8 text-center text-sm text-muted">لا نتائج</p>}
            </div>
          </Card>
        </div>

        <Card className="overflow-hidden">
          <div className="flex items-center justify-between border-b border-line px-4 py-3">
            <p className="text-sm font-semibold">حضور اليوم</p>
            <Badge tone="accent">{today.data?.length ?? 0}</Badge>
          </div>
          <div className="max-h-[560px] divide-y divide-line overflow-y-auto">
            {(today.data ?? []).map((c) => (
              <div key={c.id} className="flex items-center gap-2 px-4 py-2">
                <span className="h-1.5 w-1.5 rounded-full" style={{ background: 'var(--accent)' }} />
                <span className="min-w-0 flex-1 truncate text-[.8rem]">{c.memberName}</span>
                <span className="num text-[.7rem] text-muted">{fmtTime(c.at)}</span>
              </div>
            ))}
            {!today.data?.length && (
              <p className="px-4 py-10 text-center text-[.78rem] text-muted">
                <TriangleAlert size={16} className="mx-auto mb-2 opacity-60" />
                لم يُسجَّل أي حضور اليوم ({todayISO()})
              </p>
            )}
          </div>
        </Card>
      </div>
    </div>
  );
}
