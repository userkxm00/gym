import { Download, PieChart, TrendingUp, UserPlus, Users } from 'lucide-react';
import { api } from '../lib/api';
import { fmtMoney } from '../lib/format';
import { useAsync } from '../lib/hooks';
import { useApp } from '../store';
import { BarChart, Badge, Button, Card, PageHeader, StatCard } from '../components/ui';

export function ReportsPage() {
  const { gym } = useApp();
  const currency = gym?.currency ?? 'DZD';
  const stats = useAsync(() => api.stats());
  const members = useAsync(() => api.listMembers(''), []);
  const s = stats.data;

  const totalRevenue = (s?.revenueSeries ?? []).reduce((a, p) => a + p.value, 0);
  const arpu = s && s.activeMembers > 0 ? Math.round(s.monthRevenue / s.activeMembers) : 0;
  const retention = s && s.totalMembers > 0 ? Math.round((s.activeMembers / s.totalMembers) * 100) : 0;
  const newThisMonth = (members.data ?? []).filter((m) => m.createdAt.slice(0, 7) === new Date().toISOString().slice(0, 7)).length;

  const exportReport = () => {
    const rows = [
      ['المؤشر', 'القيمة'],
      ['أعضاء إجمالًا', String(s?.totalMembers ?? 0)],
      ['أعضاء نشطون', String(s?.activeMembers ?? 0)],
      ['ينتهي خلال 7 أيام', String(s?.expiring7 ?? 0)],
      ['منتهية', String(s?.expired ?? 0)],
      ['مداخيل الشهر', String(s?.monthRevenue ?? 0)],
      ['مصاريف الشهر', String(s?.monthExpenses ?? 0)],
      ['متوسط دخل العضو', String(arpu)],
      ['نسبة الاحتفاظ', `${retention}%`],
      ['حضور اليوم', String(s?.todayCheckins ?? 0)],
    ];
    const csv = '\uFEFF' + rows.map((r) => r.map((c) => `"${c}"`).join(',')).join('\n');
    const url = URL.createObjectURL(new Blob([csv], { type: 'text/csv;charset=utf-8' }));
    const a = document.createElement('a');
    a.href = url; a.download = 'gym-report.csv'; a.click();
    URL.revokeObjectURL(url);
  };

  return (
    <div className="anim-in">
      <PageHeader title="التقارير" subtitle="أرقام تساعدك على اتخاذ القرار"
        actions={<Button icon={<Download size={15} />} onClick={exportReport}>تصدير التقرير</Button>} />

      <div className="grid grid-cols-1 gap-3 sm:grid-cols-2 xl:grid-cols-4">
        <StatCard label="إجمالي مداخيل 6 أشهر" value={fmtMoney(totalRevenue, currency)} icon={<TrendingUp size={17} />} />
        <StatCard label="متوسط دخل العضو/شهر" value={fmtMoney(arpu, currency)} icon={<PieChart size={17} />} tone="sky" />
        <StatCard label="نسبة الاحتفاظ" value={`${retention}%`} icon={<Users size={17} />} tone="amber" hint={`${s?.activeMembers ?? 0} من ${s?.totalMembers ?? 0}`} />
        <StatCard label="أعضاء جدد هذا الشهر" value={String(newThisMonth)} icon={<UserPlus size={17} />} />
      </div>

      <div className="mt-3 grid grid-cols-1 gap-3 xl:grid-cols-2">
        <Card className="p-5">
          <p className="mb-4 text-sm font-semibold">المداخيل الشهرية</p>
          <BarChart data={s?.revenueSeries ?? []} height={200} format={(v) => fmtMoney(v, currency)} />
        </Card>
        <Card className="p-5">
          <p className="mb-4 text-sm font-semibold">الحضور — آخر 7 أيام</p>
          <BarChart data={s?.attendanceSeries ?? []} height={200} />
        </Card>
      </div>

      <div className="mt-3 grid grid-cols-1 gap-3 xl:grid-cols-2">
        <Card className="p-5">
          <p className="mb-4 text-sm font-semibold">توزيع الاشتراكات حسب العرض</p>
          <div className="space-y-3">
            {(s?.planMix ?? []).map((p) => {
              const total = (s?.planMix ?? []).reduce((a, x) => a + x.count, 0) || 1;
              const pct = Math.round((p.count / total) * 100);
              return (
                <div key={p.name}>
                  <div className="mb-1 flex items-center justify-between text-[.78rem]">
                    <span className="flex items-center gap-2"><span className="h-2 w-2 rounded-full" style={{ background: p.color }} />{p.name}</span>
                    <span className="num text-muted">{p.count} · {pct}%</span>
                  </div>
                  <div className="h-2 overflow-hidden rounded-full bg-panel2">
                    <div className="h-full rounded-full transition-all" style={{ width: `${pct}%`, background: p.color }} />
                  </div>
                </div>
              );
            })}
          </div>
        </Card>

        <Card className="p-5">
          <p className="mb-3 text-sm font-semibold">مؤشرات الصحة</p>
          <div className="space-y-2.5 text-[.8rem]">
            {[
              ['اشتراكات ستنتهي خلال 7 أيام', String(s?.expiring7 ?? 0), (s?.expiring7 ?? 0) > 0 ? 'warn' : 'good'],
              ['اشتراكات منتهية لم تُجدَّد', String(s?.expired ?? 0), (s?.expired ?? 0) > 0 ? 'bad' : 'good'],
              ['مصاريف الشهر', fmtMoney(s?.monthExpenses ?? 0, currency), 'neutral'],
              ['صافي الشهر', fmtMoney((s?.monthRevenue ?? 0) - (s?.monthExpenses ?? 0), currency), 'accent'],
            ].map(([label, value, tone]) => (
              <div key={label} className="flex items-center justify-between rounded-lg border border-line bg-panel2 px-3 py-2">
                <span className="text-muted">{label}</span>
                <Badge tone={tone as 'good' | 'warn' | 'bad' | 'accent' | 'neutral'}>{value}</Badge>
              </div>
            ))}
          </div>
        </Card>
      </div>
    </div>
  );
}
