import { useEffect, useState } from 'react';
import type { ReactNode } from 'react';
import {
  BarChart3, BadgeCheck, CloudOff, Cloud, LayoutDashboard, LogOut, Megaphone,
  ScanLine, Settings, Tags, Users, Wallet, Menu, X, Dumbbell,
} from 'lucide-react';
import { MODE, api } from '../lib/api';
import { isOpenNow } from '../lib/format';
import { useApp } from '../store';
import type { RouteName } from '../store';
import { Avatar, Badge } from './ui';

const NAV: { id: RouteName; label: string; icon: ReactNode }[] = [
  { id: 'dashboard', label: 'لوحة التحكم', icon: <LayoutDashboard size={18} className="nav-ico" /> },
  { id: 'members', label: 'الأعضاء', icon: <Users size={18} className="nav-ico" /> },
  { id: 'subscriptions', label: 'الاشتراكات', icon: <BadgeCheck size={18} className="nav-ico" /> },
  { id: 'checkin', label: 'تسجيل الحضور', icon: <ScanLine size={18} className="nav-ico" /> },
  { id: 'payments', label: 'المدفوعات والصندوق', icon: <Wallet size={18} className="nav-ico" /> },
  { id: 'plans', label: 'العروض والأسعار', icon: <Tags size={18} className="nav-ico" /> },
  { id: 'reports', label: 'التقارير', icon: <BarChart3 size={18} className="nav-ico" /> },
  { id: 'announcements', label: 'إعلانات الموقع', icon: <Megaphone size={18} className="nav-ico" /> },
  { id: 'settings', label: 'الإعدادات', icon: <Settings size={18} className="nav-ico" /> },
];

export function Shell({ children }: { children: ReactNode }) {
  const { gym, session, route, go, setGym, toast, signOut } = useApp();
  const [cloud, setCloud] = useState<'offline' | 'linked' | 'error'>('offline');
  const [navOpen, setNavOpen] = useState(false);

  useEffect(() => {
    api.cloudStatus().then((c) => setCloud(c.state)).catch(() => setCloud('offline'));
  }, []);

  if (!gym) return <>{children}</>;

  const open = isOpenNow(gym);

  const toggleOpen = async () => {
    try {
      const g = await api.setOpen(!open, 'manual');
      setGym(g);
      toast(g.isOpen ? 'النادي الآن مفتوح — تحدّث الموقع تلقائيًا' : 'تم تسجيل الإغلاق');
    } catch (e) {
      toast((e as Error).message, 'error');
    }
  };

  return (
    <div className="flex min-h-screen bg-bg text-ink">
      {/* sidebar */}
      <aside
        className={`fixed inset-y-0 end-0 z-40 w-[248px] shrink-0 border-s border-line bg-panel/80 p-3 backdrop-blur-xl transition-transform lg:static lg:translate-x-0 ${navOpen ? 'translate-x-0' : 'translate-x-full lg:translate-x-0'}`}
      >
        <div className="mb-4 flex items-center gap-2.5 px-1.5 pt-1">
          <span className="grid h-10 w-10 place-items-center rounded-xl accent-grad text-[var(--accent-ink)]">
            <Dumbbell size={20} />
          </span>
          <div className="min-w-0 flex-1">
            <p className="truncate text-sm font-bold leading-tight">{gym.name}</p>
            <p className="truncate text-[.68rem] text-muted">GYM OS · نسخة المكتب</p>
          </div>
          <button className="text-muted lg:hidden" onClick={() => setNavOpen(false)} aria-label="إغلاق القائمة"><X size={18} /></button>
        </div>

        <nav className="flex flex-col gap-1">
          {NAV.map((item) => (
            <button
              key={item.id}
              data-active={route === item.id}
              className="nav-item"
              onClick={() => { go(item.id); setNavOpen(false); }}
            >
              {item.icon}
              <span>{item.label}</span>
            </button>
          ))}
        </nav>

        <div className="absolute inset-x-3 bottom-3 space-y-2">
          <button
            onClick={toggleOpen}
            className="flex w-full items-center justify-between rounded-xl border border-line bg-panel2 px-3 py-2.5 text-start transition hover:border-[color-mix(in_oklab,var(--accent)_40%,var(--border))]"
          >
            <span>
              <span className="block text-[.7rem] text-muted">حالة النادي</span>
              <span className="text-sm font-bold" style={{ color: open ? 'var(--accent)' : 'var(--muted)' }}>
                {open ? 'مفتوح الآن' : 'مغلق الآن'}
              </span>
            </span>
            <span
              className={`h-2.5 w-2.5 rounded-full ${open ? 'live-dot' : ''}`}
              style={{ background: open ? 'var(--accent)' : 'var(--muted)' }}
            />
          </button>
          <div className="flex items-center justify-between rounded-xl border border-line bg-panel2 px-3 py-2 text-[.68rem] text-muted">
            <span className="flex items-center gap-1.5">
              {cloud === 'linked' ? <Cloud size={13} style={{ color: 'var(--accent)' }} /> : <CloudOff size={13} />}
              {cloud === 'linked' ? 'متصل بـ Supabase' : 'محلي فقط'}
            </span>
            {MODE === 'demo' && <Badge tone="warn">DEMO</Badge>}
          </div>
        </div>
      </aside>

      {/* main */}
      <div className="flex min-w-0 flex-1 flex-col">
        <header className="sticky top-0 z-30 flex items-center gap-3 border-b border-line bg-bg/80 px-4 py-3 backdrop-blur-xl sm:px-6">
          <button className="text-muted lg:hidden" onClick={() => setNavOpen(true)} aria-label="القائمة"><Menu size={20} /></button>

          <div className="min-w-0 flex-1">
            <p className="truncate text-[.72rem] text-muted">{new Date().toLocaleDateString('ar-DZ', { weekday: 'long', day: 'numeric', month: 'long', year: 'numeric' })}</p>
            <p className="truncate text-sm font-semibold">
              مرحبًا، {session?.fullName ?? 'مالك النادي'}
            </p>
          </div>

          <button
            onClick={toggleOpen}
            className="hidden items-center gap-2 rounded-full border px-3 py-1.5 text-[.74rem] font-semibold transition sm:flex"
            style={{
              borderColor: open ? 'color-mix(in oklab,var(--accent) 40%,var(--border))' : 'var(--border)',
              background: open ? 'color-mix(in oklab,var(--accent) 12%,transparent)' : 'var(--panel-2)',
              color: open ? 'var(--accent)' : 'var(--muted)',
            }}
            title="تبديل حالة الفتح/الإغلاق — يظهر فورًا في موقع الزبائن"
          >
            <span className={`h-2 w-2 rounded-full ${open ? 'live-dot' : ''}`} style={{ background: open ? 'var(--accent)' : 'var(--muted)' }} />
            {open ? 'مفتوح' : 'مغلق'}
          </button>

          <div className="flex items-center gap-2 border-s border-line ps-3">
            <Avatar name={session?.fullName ?? 'Owner'} size={34} />
            <div className="hidden leading-tight sm:block">
              <p className="text-[.78rem] font-semibold">{session?.fullName}</p>
              <p className="text-[.66rem] text-muted">{session?.email}</p>
            </div>
            <button onClick={signOut} className="rounded-lg p-1.5 text-muted transition hover:bg-panel2 hover:text-rose-400" title="تسجيل الخروج">
              <LogOut size={16} />
            </button>
          </div>
        </header>

        <main className="min-w-0 flex-1 p-4 sm:p-6">{children}</main>
      </div>
    </div>
  );
}
