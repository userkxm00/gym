import { Dumbbell } from 'lucide-react';
import { Shell } from './components/Shell';
import { Toasts } from './components/ui';
import { AnnouncementsPage } from './pages/Announcements';
import { LoginScreen, OnboardingScreen } from './pages/Auth';
import { CheckinPage } from './pages/Checkin';
import { DashboardPage } from './pages/Dashboard';
import { MembersPage } from './pages/Members';
import { PaymentsPage } from './pages/Payments';
import { PlansPage } from './pages/Plans';
import { ReportsPage } from './pages/Reports';
import { SettingsPage } from './pages/Settings';
import { SubscriptionsPage } from './pages/Subscriptions';
import { AppProvider, useApp } from './store';

function Router() {
  const { route } = useApp();
  switch (route) {
    case 'members': return <MembersPage />;
    case 'subscriptions': return <SubscriptionsPage />;
    case 'checkin': return <CheckinPage />;
    case 'payments': return <PaymentsPage />;
    case 'plans': return <PlansPage />;
    case 'reports': return <ReportsPage />;
    case 'announcements': return <AnnouncementsPage />;
    case 'settings': return <SettingsPage />;
    default: return <DashboardPage />;
  }
}

function Gate() {
  const { ready, boot, session } = useApp();

  if (!ready) {
    return (
      <div className="grid min-h-screen place-items-center bg-bg">
        <div className="flex flex-col items-center gap-3 text-muted">
          <span className="grid h-12 w-12 animate-pulse place-items-center rounded-2xl accent-grad text-[var(--accent-ink)]">
            <Dumbbell size={22} />
          </span>
          <p className="text-sm">جارٍ فتح قاعدة البيانات المحلية…</p>
        </div>
      </div>
    );
  }

  if (!session) return boot?.firstRun === false ? <LoginScreen /> : <OnboardingScreen />;

  return (
    <Shell>
      <Router />
    </Shell>
  );
}

export default function App() {
  return (
    <AppProvider>
      <Gate />
      <Toasts />
    </AppProvider>
  );
}
