-- ============================================================================
--  GYM OS · Supabase bootstrap — paste this whole file in
--  Supabase ▸ SQL Editor ▸ New query ▸ Run.
--  Generated 2026-12-30T02:08:23.542Z from 01_schema.sql, 02_rls.sql, 03_portal.sql, 04_realtime.sql
--  Safe to re-run (idempotent).
-- ============================================================================


-- ───────────────────────── 01_schema.sql ─────────────────────────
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


-- ───────────────────────── 02_rls.sql ─────────────────────────
-- ============================================================================
--  Row Level Security (part 2/4)
--  Every row belongs to a gym. A user can touch a gym's data when they are its
--  owner (gyms.owner_id) or an active staff member of it. Anonymous visitors
--  can only read the safe "portal" functions (part 3).
-- ============================================================================

create or replace function public.is_gym_staff(p_gym uuid)
returns boolean
language sql
stable
security definer
set search_path = public
as $$
  select exists (
           select 1 from public.gyms g
            where g.id = p_gym and g.owner_id = auth.uid()
         )
      or exists (
           select 1 from public.staff s
            where s.gym_id = p_gym
              and s.auth_user_id = auth.uid()
              and s.active
              and s.deleted_at is null
         );
$$;

create or replace function public.my_gym_ids()
returns setof uuid
language sql
stable
security definer
set search_path = public
as $$
  select g.id from public.gyms g where g.owner_id = auth.uid()
  union
  select s.gym_id from public.staff s
   where s.auth_user_id = auth.uid() and s.active and s.deleted_at is null;
$$;

revoke all on function public.is_gym_staff(uuid) from anon;
revoke all on function public.my_gym_ids() from anon;

-- enable RLS everywhere ------------------------------------------------------
alter table public.gyms          enable row level security;
alter table public.staff         enable row level security;
alter table public.plans         enable row level security;
alter table public.members       enable row level security;
alter table public.subscriptions enable row level security;
alter table public.payments      enable row level security;
alter table public.expenses      enable row level security;
alter table public.checkins      enable row level security;
alter table public.announcements enable row level security;
alter table public.audit_log     enable row level security;

-- gyms ----------------------------------------------------------------------
drop policy if exists gyms_select on public.gyms;
drop policy if exists gyms_insert on public.gyms;
drop policy if exists gyms_update on public.gyms;
drop policy if exists gyms_delete on public.gyms;

create policy gyms_select on public.gyms
  for select to authenticated using (public.is_gym_staff(id));
create policy gyms_insert on public.gyms
  for insert to authenticated with check (owner_id = auth.uid());
create policy gyms_update on public.gyms
  for update to authenticated
  using (public.is_gym_staff(id)) with check (public.is_gym_staff(id));
create policy gyms_delete on public.gyms
  for delete to authenticated using (owner_id = auth.uid());

-- generic gym-scoped tables --------------------------------------------------
do $$
declare t text;
begin
  foreach t in array array['staff','plans','members','subscriptions','payments',
                           'expenses','checkins','announcements']
  loop
    execute format('drop policy if exists %1$s_all on public.%1$I', t);
    execute format(
      'create policy %1$s_all on public.%1$I for all to authenticated
         using (public.is_gym_staff(gym_id))
         with check (public.is_gym_staff(gym_id))', t);
  end loop;
end;
$$;

drop policy if exists audit_log_all on public.audit_log;
create policy audit_log_all on public.audit_log
  for all to authenticated
  using (public.is_gym_staff(gym_id))
  with check (public.is_gym_staff(gym_id));

-- formula-price / public tables ---------------------------------------------
grant usage on schema public to anon, authenticated;
grant select, insert, update, delete on all tables in schema public to authenticated;
revoke all on public.audit_log from anon;
revoke all on public.members from anon;
revoke all on public.payments from anon;
revoke all on public.subscriptions from anon;
revoke all on public.staff from anon;


-- ───────────────────────── 03_portal.sql ─────────────────────────
-- ============================================================================
--  Public portal API (part 3/4)
--  These SECURITY DEFINER functions are the ONLY thing the customer website is
--  allowed to call with the anon key. They never leak phone numbers, payments
--  or other members' data.
-- ============================================================================

create or replace function public.gym_open_now(g public.gyms)
returns boolean
language plpgsql
stable
as $$
declare
  local_time timestamp;
  t          time;
  dow        smallint;
begin
  if g.status_mode = 'manual' then
    return g.is_open;
  end if;

  local_time := now() at time zone g.timezone;
  t          := local_time::time;
  dow        := extract(isodow from local_time)::smallint;

  if not (dow = any (g.open_days)) then
    return false;
  end if;

  if g.close_time > g.open_time then
    return t >= g.open_time and t < g.close_time;
  end if;

  -- closing after midnight (e.g. 08:00 → 02:00)
  return t >= g.open_time or t < g.close_time;
end;
$$;

-- ---------------------------------------------------------------------------
-- portal_gym(slug) → everything the public site needs to render the header
-- ---------------------------------------------------------------------------
create or replace function public.portal_gym(p_slug text)
returns jsonb
language plpgsql
stable
security definer
set search_path = public
as $$
declare
  g public.gyms;
begin
  select * into g
    from public.gyms
   where slug = lower(trim(p_slug))
     and deleted_at is null
     and portal_enabled
   limit 1;

  if g.id is null then
    return jsonb_build_object('ok', false, 'error', 'not_found');
  end if;

  return jsonb_build_object(
    'ok', true,
    'id', g.id,
    'name', g.name,
    'slug', g.slug,
    'logo_url', g.logo_url,
    'phone', g.phone,
    'address', g.address,
    'city', g.city,
    'timezone', g.timezone,
    'currency', g.currency,
    'open_time', to_char(g.open_time, 'HH24:MI'),
    'close_time', to_char(g.close_time, 'HH24:MI'),
    'open_days', g.open_days,
    'is_open', public.gym_open_now(g),
    'status_mode', g.status_mode,
    'notice', g.notice,
    'theme', g.theme,
    'server_time', now(),
    'updated_at', g.updated_at
  );
end;
$$;

-- ---------------------------------------------------------------------------
-- portal_member_status(slug, code, phone_last4)
-- The member identifies himself with his card code + last 4 digits of the
-- phone number registered at the gym. Returns days left, plan and status.
-- ---------------------------------------------------------------------------
create or replace function public.portal_member_status(
  p_slug       text,
  p_code       text,
  p_phone_tail text default null
)
returns jsonb
language plpgsql
stable
security definer
set search_path = public
as $$
declare
  g      public.gyms;
  m      public.members;
  s      public.subscriptions;
  days   integer;
begin
  select * into g
    from public.gyms
   where slug = lower(trim(p_slug)) and deleted_at is null and portal_enabled
   limit 1;

  if g.id is null then
    return jsonb_build_object('ok', false, 'error', 'gym_not_found');
  end if;

  select * into m
    from public.members
   where gym_id = g.id
     and lower(code) = lower(trim(p_code))
     and deleted_at is null
   limit 1;

  if m.id is null then
    return jsonb_build_object('ok', false, 'error', 'member_not_found');
  end if;

  if coalesce(trim(p_phone_tail), '') <> ''
     and right(regexp_replace(coalesce(m.phone, ''), '\D', '', 'g'), 4)
         <> right(regexp_replace(p_phone_tail, '\D', '', 'g'), 4) then
    return jsonb_build_object('ok', false, 'error', 'phone_mismatch');
  end if;

  select * into s
    from public.subscriptions
   where member_id = m.id and deleted_at is null and status <> 'cancelled'
   order by end_date desc
   limit 1;

  if s.id is null then
    return jsonb_build_object('ok', true, 'member', jsonb_build_object(
      'full_name', m.full_name,
      'code', m.code,
      'has_subscription', false,
      'status', 'none'
    ));
  end if;

  days := (s.end_date - current_date);

  return jsonb_build_object(
    'ok', true,
    'member', jsonb_build_object(
      'full_name', m.full_name,
      'code', m.code,
      'photo_url', m.photo_url,
      'has_subscription', true,
      'plan_name', s.plan_name,
      'start_date', s.start_date,
      'end_date', s.end_date,
      'days_left', days,
      'status', case
                  when s.status = 'frozen' then 'frozen'
                  when days < 0 then 'expired'
                  else 'active'
                end,
      'sessions_left', s.sessions_left,
      'sessions_total', s.sessions_total
    )
  );
end;
$$;

-- ---------------------------------------------------------------------------
-- portal_announcements(slug)
-- ---------------------------------------------------------------------------
create or replace function public.portal_announcements(p_slug text)
returns jsonb
language plpgsql
stable
security definer
set search_path = public
as $$
declare
  g  public.gyms;
  js jsonb;
begin
  select * into g from public.gyms
   where slug = lower(trim(p_slug)) and deleted_at is null and portal_enabled limit 1;

  if g.id is null then
    return '[]'::jsonb;
  end if;

  select coalesce(jsonb_agg(x order by x.pinned desc, x.created_at desc), '[]'::jsonb)
    into js
    from (
      select a.id, a.title, a.body, a.pinned, a.created_at
        from public.announcements a
       where a.gym_id = g.id and a.published and a.deleted_at is null
       order by a.pinned desc, a.created_at desc
       limit 10
    ) x;

  return js;
end;
$$;

-- ---------------------------------------------------------------------------
-- set_gym_status(slug, open) — used by the web admin panel / desktop app
-- Only the gym owner (authenticated) may flip the switch.
-- ---------------------------------------------------------------------------
create or replace function public.set_gym_status(p_gym uuid, p_open boolean)
returns jsonb
language plpgsql
security definer
set search_path = public
as $$
begin
  if not public.is_gym_staff(p_gym) then
    raise exception 'not authorized' using errcode = '42501';
  end if;

  update public.gyms
     set status_mode = 'manual',
         is_open     = p_open,
         updated_at  = now()
   where id = p_gym;

  return jsonb_build_object('ok', true, 'is_open', p_open);
end;
$$;

-- ---------------------------------------------------------------------------
-- Grants: only the portal functions are reachable with the anon key.
-- ---------------------------------------------------------------------------
revoke all on function public.gym_open_now(public.gyms) from anon, authenticated;
revoke all on function public.portal_gym(text) from public;
revoke all on function public.portal_member_status(text, text, text) from public;
revoke all on function public.portal_announcements(text) from public;
revoke all on function public.set_gym_status(uuid, boolean) from public;

grant execute on function public.portal_gym(text) to anon, authenticated;
grant execute on function public.portal_member_status(text, text, text) to anon, authenticated;
grant execute on function public.portal_announcements(text) to anon, authenticated;
grant execute on function public.set_gym_status(uuid, boolean) to authenticated;


-- ───────────────────────── 04_realtime.sql ─────────────────────────
-- ============================================================================
--  Realtime + housekeeping (part 4/4)
-- ============================================================================

-- The customer portal polls portal_gym() every 30s, which is enough for the
-- open/closed switch. If you also want push updates, publish the table:
do $$
begin
  alter publication supabase_realtime add table public.gyms;
exception
  when duplicate_object then null;
  when undefined_object then null;
end;
$$;

-- A tiny helper view for dashboards / external BI tools.
create or replace view public.v_active_members as
select s.gym_id,
       count(*) filter (where s.status = 'active' and s.end_date >= current_date) as active_members,
       count(*) filter (where s.end_date < current_date)                          as expired_members,
       coalesce(sum(s.paid_amount), 0)                                            as collected
  from public.subscriptions s
 where s.deleted_at is null
 group by s.gym_id;

grant select on public.v_active_members to authenticated;

-- Keep the audit log lean: drop entries older than a year.
-- (Supabase Cron / pg_cron, optional)
-- select cron.schedule('purge_audit', '0 3 * * *',
--   $$delete from public.audit_log where at < now() - interval '365 days'$$);
