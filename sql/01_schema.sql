-- ============================================================================
--  IRONHOUSE / GYM OS  ·  Supabase schema (part 1/4)
--  Run the bundled file gym_supabase_full.sql in Supabase ▸ SQL Editor instead
--  of running the four parts by hand. This file only holds the tables.
-- ============================================================================

-- gen_random_uuid() is built into PostgreSQL 13+ (Supabase runs 15+).

-- ─────────────────────────────────────────────────────────────── gyms ───────
create table if not exists public.gyms (
  id               uuid primary key default gen_random_uuid(),
  owner_id         uuid not null references auth.users (id) on delete cascade,
  name             text not null,
  slug             text not null unique,
  logo_url         text,
  phone            text,
  address          text,
  city             text,
  country          text not null default 'DZ',
  timezone         text not null default 'Africa/Algiers',
  currency         text not null default 'DZD',
  open_time        time not null default '06:00',
  close_time       time not null default '23:00',
  status_mode      text not null default 'auto' check (status_mode in ('auto', 'manual')),
  is_open          boolean not null default false,
  open_days        smallint[] not null default '{1,2,3,4,5,6,7}',
  notice           text,
  theme            jsonb not null default jsonb_build_object(
                     'preset', 'emerald', 'accent', '#10b981', 'mode', 'dark',
                     'radius', 16, 'font', 'Cairo'),
  portal_enabled   boolean not null default true,
  created_at       timestamptz not null default now(),
  updated_at       timestamptz not null default now(),
  deleted_at       timestamptz
);

-- ────────────────────────────────────────────────────────────── staff ───────
create table if not exists public.staff (
  id            uuid primary key default gen_random_uuid(),
  gym_id        uuid not null references public.gyms (id) on delete cascade,
  auth_user_id  uuid references auth.users (id) on delete set null,
  full_name     text not null,
  email         text,
  phone         text,
  role          text not null default 'receptionist'
                check (role in ('owner', 'manager', 'trainer', 'receptionist')),
  active        boolean not null default true,
  created_at    timestamptz not null default now(),
  updated_at    timestamptz not null default now(),
  deleted_at    timestamptz
);

-- ───────────────────────────────────────────────────────────── plans ───────
create table if not exists public.plans (
  id            uuid primary key default gen_random_uuid(),
  gym_id        uuid not null references public.gyms (id) on delete cascade,
  name          text not null,
  kind          text not null default 'time' check (kind in ('time', 'sessions')),
  duration_days integer not null default 30 check (duration_days >= 0),
  sessions      integer not null default 0 check (sessions >= 0),
  price         numeric(12, 2) not null default 0 check (price >= 0),
  description   text,
  color         text not null default '#10b981',
  active        boolean not null default true,
  sort          integer not null default 0,
  created_at    timestamptz not null default now(),
  updated_at    timestamptz not null default now(),
  deleted_at    timestamptz
);

-- ──────────────────────────────────────────────────────────── members ───────
create table if not exists public.members (
  id              uuid primary key default gen_random_uuid(),
  gym_id          uuid not null references public.gyms (id) on delete cascade,
  code            text not null,
  full_name       text not null,
  phone           text,
  email           text,
  gender          text check (gender in ('male', 'female', 'other')),
  birth_date      date,
  photo_url       text,
  emergency_phone text,
  goal            text,
  notes           text,
  status          text not null default 'active'
                  check (status in ('active', 'paused', 'archived')),
  created_at      timestamptz not null default now(),
  updated_at      timestamptz not null default now(),
  deleted_at      timestamptz,
  unique (gym_id, code)
);

-- ──────────────────────────────────────────────────────── subscriptions ─────
create table if not exists public.subscriptions (
  id             uuid primary key default gen_random_uuid(),
  gym_id         uuid not null references public.gyms (id) on delete cascade,
  member_id      uuid not null references public.members (id) on delete cascade,
  plan_id        uuid references public.plans (id) on delete set null,
  plan_name      text not null default '',
  start_date     date not null default current_date,
  end_date       date not null,
  sessions_total integer not null default 0,
  sessions_left  integer not null default 0,
  price          numeric(12, 2) not null default 0,
  discount       numeric(12, 2) not null default 0,
  paid_amount    numeric(12, 2) not null default 0,
  status         text not null default 'active'
                 check (status in ('active', 'expired', 'frozen', 'cancelled')),
  freeze_days    integer not null default 0,
  notes          text,
  created_at     timestamptz not null default now(),
  updated_at     timestamptz not null default now(),
  deleted_at     timestamptz
);

-- ─────────────────────────────────────────────────────────── payments ───────
create table if not exists public.payments (
  id              uuid primary key default gen_random_uuid(),
  gym_id          uuid not null references public.gyms (id) on delete cascade,
  member_id       uuid references public.members (id) on delete set null,
  subscription_id uuid references public.subscriptions (id) on delete set null,
  amount          numeric(12, 2) not null check (amount >= 0),
  method          text not null default 'cash'
                  check (method in ('cash', 'card', 'transfer', 'other')),
  reference       text,
  note            text,
  paid_at         timestamptz not null default now(),
  created_by      text,
  created_at      timestamptz not null default now(),
  updated_at      timestamptz not null default now(),
  deleted_at      timestamptz
);

-- ─────────────────────────────────────────────────────────── expenses ───────
create table if not exists public.expenses (
  id         uuid primary key default gen_random_uuid(),
  gym_id     uuid not null references public.gyms (id) on delete cascade,
  title      text not null,
  category   text not null default 'general',
  amount     numeric(12, 2) not null check (amount >= 0),
  spent_at   date not null default current_date,
  note       text,
  created_at timestamptz not null default now(),
  updated_at timestamptz not null default now(),
  deleted_at timestamptz
);

-- ─────────────────────────────────────────────────────────── check-ins ──────
create table if not exists public.checkins (
  id              uuid primary key default gen_random_uuid(),
  gym_id          uuid not null references public.gyms (id) on delete cascade,
  member_id       uuid not null references public.members (id) on delete cascade,
  subscription_id uuid references public.subscriptions (id) on delete set null,
  at              timestamptz not null default now(),
  source          text not null default 'manual'
                  check (source in ('manual', 'qr', 'kiosk')),
  created_at      timestamptz not null default now(),
  updated_at      timestamptz not null default now(),
  deleted_at      timestamptz
);

-- ─────────────────────────────────────────────────────── announcements ──────
create table if not exists public.announcements (
  id         uuid primary key default gen_random_uuid(),
  gym_id     uuid not null references public.gyms (id) on delete cascade,
  title      text not null,
  body       text not null default '',
  pinned     boolean not null default false,
  published  boolean not null default true,
  created_at timestamptz not null default now(),
  updated_at timestamptz not null default now(),
  deleted_at timestamptz
);

-- ────────────────────────────────────────────────────────── audit log ───────
create table if not exists public.audit_log (
  id         uuid primary key default gen_random_uuid(),
  gym_id     uuid not null references public.gyms (id) on delete cascade,
  actor      text,
  action     text not null,
  entity     text,
  entity_id  text,
  meta       jsonb not null default '{}'::jsonb,
  at         timestamptz not null default now()
);

-- ───────────────────────────────────────────────────────────── indexes ──────
create index if not exists members_gym_idx        on public.members (gym_id) where deleted_at is null;
create index if not exists members_name_idx       on public.members (gym_id, full_name);
create index if not exists members_phone_idx      on public.members (gym_id, phone);
create index if not exists subs_gym_idx           on public.subscriptions (gym_id) where deleted_at is null;
create index if not exists subs_member_idx        on public.subscriptions (member_id, end_date desc);
create index if not exists subs_end_idx           on public.subscriptions (gym_id, end_date);
create index if not exists payments_gym_at_idx    on public.payments (gym_id, paid_at desc);
create index if not exists checkins_gym_at_idx    on public.checkins (gym_id, at desc);
create index if not exists checkins_member_idx    on public.checkins (member_id, at desc);
create index if not exists plans_gym_idx          on public.plans (gym_id);
create index if not exists staff_gym_idx          on public.staff (gym_id);
create index if not exists staff_auth_idx         on public.staff (auth_user_id);

-- ──────────────────────────────────────────── updated_at maintenance ──────
create or replace function public.touch_updated_at()
returns trigger
language plpgsql
as $$
begin
  new.updated_at := now();
  return new;
end;
$$;

do $$
declare t text;
begin
  foreach t in array array['gyms','staff','plans','members','subscriptions','payments',
                           'expenses','checkins','announcements']
  loop
    execute format('drop trigger if exists trg_touch_%1$s on public.%1$I', t);
    execute format(
      'create trigger trg_touch_%1$s before update on public.%1$I
       for each row execute function public.touch_updated_at()', t);
  end loop;
end;
$$;

-- ─────────────────────────────────────── default plans for a new gym ───────
create or replace function public.seed_default_plans()
returns trigger
language plpgsql
security definer
set search_path = public
as $$
begin
  insert into public.plans (gym_id, name, kind, duration_days, price, color, sort)
  values
    (new.id, 'Monthly · شهري',   'time', 30,  3000, '#10b981', 1),
    (new.id, 'Quarterly · 3 أشهر','time', 90,  8000, '#3b82f6', 2),
    (new.id, 'Yearly · سنوي',    'time', 365, 28000,'#8b5cf6', 3),
    (new.id, 'Day pass · يومي',  'time', 1,   300,  '#f59e0b', 4);
  return new;
end;
$$;

drop trigger if exists trg_seed_plans on public.gyms;
create trigger trg_seed_plans
after insert on public.gyms
for each row execute function public.seed_default_plans();
