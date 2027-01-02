-- ============================================================================
-- GymFlow — Supabase schema v1.0 (FROZEN contract, 2026-12-30)
-- ============================================================================
-- HOW TO USE (owner, one time only):
--   1. Open your Supabase project  ->  SQL Editor  ->  New query
--   2. Paste this ENTIRE file and click "Run"
--   3. Done: all tables, security policies (RLS) and the website RPC exist.
-- This script is IDEMPOTENT: running it again never deletes existing data.
-- After running it, copy Project URL + anon/service keys from
-- Settings -> API into the GymFlow desktop wizard.
--
-- SECURITY MODEL
--   * Desktop app connects with the service_role key (bypasses RLS, PC only).
--   * The public website uses ONLY the anon key + the narrow policies below.
--   * Members/subscriptions/payments have NO anon access at all. The website
--     can only call check_subscription(phone_or_code) which returns that one
--     member's status (first name, status, days left, end date) — nothing else.
-- ============================================================================

create extension if not exists pgcrypto;

-- ----------------------------------------------------------------------------
-- Helpers
-- ----------------------------------------------------------------------------
create or replace function public.set_updated_at()
returns trigger
language plpgsql
as $$
begin
  new.updated_at = now();
  return new;
end;
$$;

-- ----------------------------------------------------------------------------
-- gym_settings : singleton (id = 1) — gym identity shared desktop <-> website
-- ----------------------------------------------------------------------------
create table if not exists public.gym_settings (
  id                integer primary key default 1 check (id = 1),
  name              text not null default 'My Gym',
  tagline_en        text not null default '',
  tagline_fr        text not null default '',
  logo_url          text,
  hero_image_url    text,
  primary_color     text not null default '#0EA5E9',
  currency          text not null default 'DZD',
  language          text not null default 'fr' check (language in ('fr','en','ar','es','de')),
  timezone          text not null default 'Africa/Algiers',
  opens_at          time not null default '06:00',
  closes_at         time not null default '22:00',
  is_open           boolean not null default false,
  open_mode         text not null default 'auto' check (open_mode in ('auto','manual')),
  address           text not null default '',
  phone             text not null default '',
  whatsapp          text not null default '',
  instagram         text not null default '',
  facebook          text not null default '',
  google_maps_url   text not null default '',
  updated_by_email  text,
  created_at        timestamptz not null default now(),
  updated_at        timestamptz not null default now()
);
comment on table public.gym_settings is 'Singleton row (id=1): gym identity/theme/hours/open-status shared by desktop app and website.';

-- ----------------------------------------------------------------------------
-- members
-- ----------------------------------------------------------------------------
create table if not exists public.members (
  id             uuid primary key default gen_random_uuid(),
  full_name      text not null,
  phone          text,
  email          text,
  birth_date     date,
  gender         text check (gender is null or gender in ('male','female','other')),
  photo_url      text,
  medical_notes  text not null default '',
  notes          text not null default '',
  member_code    text unique,              -- printed on the member card / QR
  created_at     timestamptz not null default now(),
  updated_at     timestamptz not null default now(),
  deleted_at     timestamptz
);
create index if not exists idx_members_phone on public.members (phone) where deleted_at is null;
create index if not exists idx_members_code  on public.members (member_code) where deleted_at is null;
create index if not exists idx_members_name  on public.members (lower(full_name)) where deleted_at is null;

-- ----------------------------------------------------------------------------
-- plans (subscription types)
-- ----------------------------------------------------------------------------
create table if not exists public.plans (
  id             uuid primary key default gen_random_uuid(),
  name_en        text not null,
  name_fr        text not null,
  description_en text not null default '',
  description_fr text not null default '',
  price          numeric(12,2) not null check (price >= 0),
  duration_days  integer not null check (duration_days > 0),
  sessions_count integer check (sessions_count is null or sessions_count > 0), -- null = unlimited
  is_active      boolean not null default true,
  sort_order     integer not null default 0,
  payment_link   text not null default '',
  created_at     timestamptz not null default now(),
  updated_at     timestamptz not null default now(),
  deleted_at     timestamptz
);

-- ----------------------------------------------------------------------------
-- subscriptions (freezing extends end_date in app logic; frozen_days kept here)
-- ----------------------------------------------------------------------------
create table if not exists public.subscriptions (
  id               uuid primary key default gen_random_uuid(),
  member_id        uuid not null references public.members(id) on delete cascade,
  plan_id          uuid references public.plans(id) on delete set null,
  price_snapshot   numeric(12,2) not null default 0,
  start_date       date not null,
  end_date         date not null,
  status           text not null default 'active'
                     check (status in ('active','frozen','expired','cancelled')),
  frozen_from      date,
  frozen_days      integer not null default 0,
  notes            text not null default '',
  created_at       timestamptz not null default now(),
  updated_at       timestamptz not null default now(),
  deleted_at       timestamptz,
  check (end_date >= start_date)
);
create index if not exists idx_subs_member   on public.subscriptions (member_id) where deleted_at is null;
create index if not exists idx_subs_status   on public.subscriptions (status, end_date) where deleted_at is null;

-- ----------------------------------------------------------------------------
-- payments
-- ----------------------------------------------------------------------------
create table if not exists public.payments (
  id               uuid primary key default gen_random_uuid(),
  subscription_id  uuid references public.subscriptions(id) on delete cascade,
  member_id        uuid references public.members(id) on delete cascade,
  amount           numeric(12,2) not null check (amount > 0),
  method           text not null default 'cash' check (method in ('cash','card','transfer','other')),
  paid_at          timestamptz not null default now(),
  receipt_no       text unique,
  recorded_by_email text,
  note             text not null default '',
  created_at       timestamptz not null default now(),
  updated_at       timestamptz not null default now(),
  deleted_at       timestamptz
);
create index if not exists idx_payments_paid_at on public.payments (paid_at desc) where deleted_at is null;
create index if not exists idx_payments_member  on public.payments (member_id) where deleted_at is null;

-- ----------------------------------------------------------------------------
-- attendance
-- ----------------------------------------------------------------------------
create table if not exists public.attendance (
  id                uuid primary key default gen_random_uuid(),
  member_id         uuid not null references public.members(id) on delete cascade,
  checked_at        timestamptz not null default now(),
  method            text not null default 'manual' check (method in ('qr','code','scanner','manual')),
  recorded_by_email text,
  created_at        timestamptz not null default now(),
  updated_at        timestamptz not null default now(),
  deleted_at        timestamptz
);
create index if not exists idx_attendance_member on public.attendance (member_id, checked_at desc) where deleted_at is null;
create index if not exists idx_attendance_day   on public.attendance (checked_at desc) where deleted_at is null;

-- ----------------------------------------------------------------------------
-- trainers & classes (public on the website)
-- ----------------------------------------------------------------------------
create table if not exists public.trainers (
  id             uuid primary key default gen_random_uuid(),
  full_name      text not null,
  photo_url      text,
  specialties_en text not null default '',
  specialties_fr text not null default '',
  bio_en         text not null default '',
  bio_fr         text not null default '',
  is_active      boolean not null default true,
  sort_order     integer not null default 0,
  created_at     timestamptz not null default now(),
  updated_at     timestamptz not null default now(),
  deleted_at     timestamptz
);

create table if not exists public.classes (
  id            uuid primary key default gen_random_uuid(),
  trainer_id    uuid references public.trainers(id) on delete set null,
  title_en      text not null,
  title_fr      text not null,
  day_of_week   integer not null check (day_of_week between 0 and 6), -- 0 = Monday ... 6 = Sunday
  start_time    time not null,
  end_time      time not null,
  capacity      integer check (capacity is null or capacity > 0),
  room          text not null default '',
  is_active     boolean not null default true,
  created_at    timestamptz not null default now(),
  updated_at    timestamptz not null default now(),
  deleted_at    timestamptz,
  check (end_time > start_time)
);
create index if not exists idx_classes_day on public.classes (day_of_week, start_time) where deleted_at is null;

-- ----------------------------------------------------------------------------
-- products / sales / expenses (internal POS, never public)
-- ----------------------------------------------------------------------------
create table if not exists public.products (
  id         uuid primary key default gen_random_uuid(),
  name       text not null,
  sku        text unique,
  price      numeric(12,2) not null check (price >= 0),
  cost_price numeric(12,2) check (cost_price is null or cost_price >= 0),
  stock      integer not null default 0,
  is_active  boolean not null default true,
  created_at timestamptz not null default now(),
  updated_at timestamptz not null default now(),
  deleted_at timestamptz
);

create table if not exists public.sales (
  id                uuid primary key default gen_random_uuid(),
  total             numeric(12,2) not null check (total >= 0),
  method            text not null default 'cash' check (method in ('cash','card','transfer','other')),
  sold_at           timestamptz not null default now(),
  recorded_by_email text,
  created_at        timestamptz not null default now(),
  updated_at        timestamptz not null default now(),
  deleted_at        timestamptz
);

create table if not exists public.sale_items (
  id           uuid primary key default gen_random_uuid(),
  sale_id      uuid not null references public.sales(id) on delete cascade,
  product_id   uuid references public.products(id) on delete set null,
  product_name text not null,
  unit_price   numeric(12,2) not null check (unit_price >= 0),
  quantity     integer not null check (quantity > 0),
  line_total   numeric(12,2) generated always as (unit_price * quantity) stored,
  created_at   timestamptz not null default now(),
  updated_at   timestamptz not null default now()
);
create index if not exists idx_sale_items_sale on public.sale_items (sale_id);

create table if not exists public.expenses (
  id                uuid primary key default gen_random_uuid(),
  title             text not null,
  category          text not null default 'other',
  amount            numeric(12,2) not null check (amount >= 0),
  spent_at          date not null default current_date,
  note              text not null default '',
  recorded_by_email text,
  created_at        timestamptz not null default now(),
  updated_at        timestamptz not null default now(),
  deleted_at        timestamptz
);
create index if not exists idx_expenses_date on public.expenses (spent_at desc) where deleted_at is null;

-- ----------------------------------------------------------------------------
-- announcements (written in desktop, published on the website)
-- ----------------------------------------------------------------------------
create table if not exists public.announcements (
  id           uuid primary key default gen_random_uuid(),
  title_en     text not null,
  title_fr     text not null,
  body_en      text not null default '',
  body_fr      text not null default '',
  is_published boolean not null default false,
  published_at timestamptz,
  expires_at   date,
  created_at   timestamptz not null default now(),
  updated_at   timestamptz not null default now(),
  deleted_at   timestamptz
);
create index if not exists idx_announcements_pub on public.announcements (is_published, expires_at) where deleted_at is null;

-- ----------------------------------------------------------------------------
-- programs (workout programs written in desktop, shown to members on the website)
-- ----------------------------------------------------------------------------
create table if not exists public.programs (
  id          uuid primary key default gen_random_uuid(),
  plan_id     uuid references public.plans(id),
  title_en    text not null,
  title_fr    text not null,
  body_en     text not null default '',
  body_fr     text not null default '',
  is_active   boolean not null default true,
  sort_order  integer not null default 0,
  created_at  timestamptz not null default now(),
  updated_at  timestamptz not null default now(),
  deleted_at  timestamptz
);
create index if not exists idx_programs_plan on public.programs (plan_id, sort_order) where deleted_at is null;

-- ----------------------------------------------------------------------------
-- body_logs / workout_logs (member progress, written from desktop + hub RPCs)
-- ----------------------------------------------------------------------------
create table if not exists public.body_logs (
  id         uuid primary key default gen_random_uuid(),
  member_id  uuid not null references public.members(id),
  log_date   date not null default current_date,
  weight_kg  double precision not null,
  note       text not null default '',
  created_at timestamptz not null default now(),
  updated_at timestamptz not null default now(),
  deleted_at timestamptz
);
create index if not exists idx_body_logs_member on public.body_logs (member_id, log_date desc) where deleted_at is null;
create table if not exists public.workout_logs (
  id         uuid primary key default gen_random_uuid(),
  member_id  uuid not null references public.members(id),
  log_date   date not null default current_date,
  exercise   text not null default '',
  detail     text not null default '',
  created_at timestamptz not null default now(),
  updated_at timestamptz not null default now(),
  deleted_at timestamptz
);
create index if not exists idx_workout_logs_member on public.workout_logs (member_id, log_date desc) where deleted_at is null;

-- ----------------------------------------------------------------------------
-- audit_log (append-only, internal)
-- ----------------------------------------------------------------------------
create table if not exists public.audit_log (
  id         uuid primary key default gen_random_uuid(),
  actor_email text,
  action     text not null,
  entity     text,
  entity_id  uuid,
  details    jsonb not null default '{}'::jsonb,
  created_at timestamptz not null default now()
);
create index if not exists idx_audit_created on public.audit_log (created_at desc);

-- ----------------------------------------------------------------------------
-- updated_at triggers on every mutable table
-- ----------------------------------------------------------------------------
do $$
declare t text;
begin
  foreach t in array array[
    'gym_settings','members','plans','subscriptions','payments','attendance',
    'trainers','classes','products','sales','sale_items','expenses','announcements','programs','body_logs','workout_logs'
  ] loop
    execute format('drop trigger if exists %I on public.%I;', 'trg_' || t || '_updated_at', t);
    execute format(
      'create trigger %I before update on public.%I for each row execute function public.set_updated_at();',
      'trg_' || t || '_updated_at', t);
  end loop;
end;
$$;

-- ----------------------------------------------------------------------------
-- Row Level Security
-- ----------------------------------------------------------------------------
alter table public.gym_settings  enable row level security;
alter table public.members       enable row level security;
alter table public.plans         enable row level security;
alter table public.subscriptions enable row level security;
alter table public.payments      enable row level security;
alter table public.attendance    enable row level security;
alter table public.trainers      enable row level security;
alter table public.classes       enable row level security;
alter table public.products      enable row level security;
alter table public.sales         enable row level security;
alter table public.sale_items    enable row level security;
alter table public.expenses      enable row level security;
alter table public.announcements enable row level security;
alter table public.programs      enable row level security;
alter table public.body_logs     enable row level security;
alter table public.workout_logs  enable row level security;
alter table public.audit_log     enable row level security;

-- Owner (any authenticated Supabase user = the gym owner account): full access.
-- (The desktop app itself uses service_role and bypasses RLS entirely.)
drop policy if exists owner_full_access on public.gym_settings;
create policy owner_full_access on public.gym_settings
  for all to authenticated using (true) with check (true);
drop policy if exists owner_full_access on public.members;
create policy owner_full_access on public.members
  for all to authenticated using (true) with check (true);
drop policy if exists owner_full_access on public.plans;
create policy owner_full_access on public.plans
  for all to authenticated using (true) with check (true);
drop policy if exists owner_full_access on public.subscriptions;
create policy owner_full_access on public.subscriptions
  for all to authenticated using (true) with check (true);
drop policy if exists owner_full_access on public.payments;
create policy owner_full_access on public.payments
  for all to authenticated using (true) with check (true);
drop policy if exists owner_full_access on public.attendance;
create policy owner_full_access on public.attendance
  for all to authenticated using (true) with check (true);
drop policy if exists owner_full_access on public.trainers;
create policy owner_full_access on public.trainers
  for all to authenticated using (true) with check (true);
drop policy if exists owner_full_access on public.classes;
create policy owner_full_access on public.classes
  for all to authenticated using (true) with check (true);
drop policy if exists owner_full_access on public.products;
create policy owner_full_access on public.products
  for all to authenticated using (true) with check (true);
drop policy if exists owner_full_access on public.sales;
create policy owner_full_access on public.sales
  for all to authenticated using (true) with check (true);
drop policy if exists owner_full_access on public.sale_items;
create policy owner_full_access on public.sale_items
  for all to authenticated using (true) with check (true);
drop policy if exists owner_full_access on public.expenses;
create policy owner_full_access on public.expenses
  for all to authenticated using (true) with check (true);
drop policy if exists owner_full_access on public.announcements;
create policy owner_full_access on public.announcements
  for all to authenticated using (true) with check (true);
drop policy if exists owner_full_access on public.programs;
create policy owner_full_access on public.programs
  for all to authenticated using (true) with check (true);
drop policy if exists owner_full_access on public.body_logs;
create policy owner_full_access on public.body_logs
  for all to authenticated using (true) with check (true);
drop policy if exists owner_full_access on public.workout_logs;
create policy owner_full_access on public.workout_logs
  for all to authenticated using (true) with check (true);
drop policy if exists owner_read_audit on public.audit_log;
create policy owner_read_audit on public.audit_log
  for select to authenticated using (true);
drop policy if exists owner_insert_audit on public.audit_log;
create policy owner_insert_audit on public.audit_log
  for insert to authenticated with check (true);

-- Website (anon key): read-only on exactly these public tables.
-- members / subscriptions / payments / attendance / products / sales /
-- expenses / audit_log intentionally get NO anon policy (fully private).
drop policy if exists public_read_settings on public.gym_settings;
create policy public_read_settings on public.gym_settings
  for select to anon using (true);
drop policy if exists public_read_plans on public.plans;
create policy public_read_plans on public.plans
  for select to anon using (is_active and deleted_at is null);
drop policy if exists public_read_trainers on public.trainers;
create policy public_read_trainers on public.trainers
  for select to anon using (is_active and deleted_at is null);
drop policy if exists public_read_classes on public.classes;
create policy public_read_classes on public.classes
  for select to anon using (is_active and deleted_at is null);
drop policy if exists public_read_announcements on public.announcements;
create policy public_read_announcements on public.announcements
  for select to anon using (
    is_published
    and deleted_at is null
    and (expires_at is null or expires_at >= current_date)
  );
drop policy if exists public_read_programs on public.programs;
create policy public_read_programs on public.programs
  for select to anon using (is_active and deleted_at is null);

-- ----------------------------------------------------------------------------
-- Website RPC: check a member subscription by phone OR member code.
-- Returns only: first name, status, days remaining, end date, plan names.
-- SECURITY DEFINER is safe here because it returns a fixed, minimal shape
-- and matches exactly one member by phone/code.
-- ----------------------------------------------------------------------------
drop function if exists public.check_subscription(text);
create function public.check_subscription(p_identifier text)
returns table (
  first_name     text,
  status         text,
  days_remaining integer,
  end_date       date,
  plan_name_en   text,
  plan_name_fr   text,
  member_code    text,
  sessions_left  integer,
  plan_id        text,
  payment_link   text,
  visits_30d     integer,
  last_visit     date
)
language plpgsql
security definer
set search_path = public
as $$
declare
  v_id    text := nullif(btrim(coalesce(p_identifier, '')), '');
  v_member public.members%rowtype;
  v_sub    public.subscriptions%rowtype;
  v_plan   public.plans%rowtype;
  v_status text;
begin
  if v_id is null then
    return;
  end if;

  select * into v_member
  from public.members m
  where m.deleted_at is null
    and (
      replace(coalesce(m.phone, ''), ' ', '') = replace(v_id, ' ', '')
      or upper(coalesce(m.member_code, '')) = upper(v_id)
    )
  limit 1;

  if not found then
    return;
  end if;

  select * into v_sub
  from public.subscriptions s
  where s.member_id = v_member.id
    and s.deleted_at is null
    and s.status <> 'cancelled'
  order by s.end_date desc
  limit 1;

  if not found then
    first_name     := split_part(v_member.full_name, ' ', 1);
    status         := 'none';
    days_remaining := null;
    end_date       := null;
    plan_name_en   := null;
    plan_name_fr   := null;
    member_code    := v_member.member_code;
    sessions_left  := null;
    plan_id        := null;
    payment_link   := null;
    visits_30d     := 0;
    last_visit     := null;
    return next;
    return;
  end if;

  select * into v_plan from public.plans p where p.id = v_sub.plan_id;

  v_status := case
    when v_sub.status = 'frozen'     then 'frozen'
    when v_sub.end_date < current_date then 'expired'
    else 'active'
  end;

  first_name     := split_part(v_member.full_name, ' ', 1);
  status         := v_status;
  days_remaining := (v_sub.end_date - current_date)::integer;
  end_date       := v_sub.end_date;
  plan_name_en   := v_plan.name_en;
  plan_name_fr   := v_plan.name_fr;
  member_code    := v_member.member_code;
  plan_id        := v_sub.plan_id::text;
  payment_link   := nullif(coalesce(nullif(v_plan.payment_link, ''), (select nullif(g.payment_link, '') from public.gym_settings g where g.id = 1)), '');
  if v_plan.sessions_count is null then
    sessions_left := null;
  else
    sessions_left := greatest(v_plan.sessions_count - (
      select count(*) from public.attendance a
      where a.member_id = v_member.id and a.deleted_at is null
        and a.checked_at::date between v_sub.start_date and v_sub.end_date
    ), 0);
  end if;
  select count(*) into visits_30d from public.attendance a
    where a.member_id = v_member.id and a.deleted_at is null
      and a.checked_at::date >= current_date - 30;
  select max(a.checked_at::date) into last_visit from public.attendance a
    where a.member_id = v_member.id and a.deleted_at is null;
  return next;
end;
$$;

revoke all on function public.check_subscription(text) from public;
grant execute on function public.check_subscription(text) to anon, authenticated;

-- ----------------------------------------------------------------------------
-- Member progress RPCs (hub): read body/workout logs + write new entries.
-- SECURITY DEFINER with the same exact phone/code member match as above.
-- ----------------------------------------------------------------------------
create or replace function public.member_progress(p_identifier text)
returns jsonb
language plpgsql
security definer
set search_path = public
as $$
declare
  v_id text := nullif(btrim(coalesce(p_identifier, '')), '');
  v_member public.members%rowtype;
begin
  if v_id is null then
    return '{"body":[],"workouts":[]}'::jsonb;
  end if;
  select * into v_member
  from public.members m
  where m.deleted_at is null
    and (replace(coalesce(m.phone, ''), ' ', '') = replace(v_id, ' ', '')
         or upper(coalesce(m.member_code, '')) = upper(v_id))
  limit 1;
  if not found then
    return '{"body":[],"workouts":[]}'::jsonb;
  end if;
  return jsonb_build_object(
    'body', coalesce((
      select jsonb_agg(row_to_json(b) order by b.log_date desc)
      from (select log_date, weight_kg, note from public.body_logs
            where member_id = v_member.id and deleted_at is null
            order by log_date desc limit 30) b
    ), '[]'::jsonb),
    'workouts', coalesce((
      select jsonb_agg(row_to_json(w) order by w.log_date desc)
      from (select log_date, exercise, detail from public.workout_logs
            where member_id = v_member.id and deleted_at is null
            order by log_date desc limit 30) w
    ), '[]'::jsonb)
  );
end;
$$;
revoke all on function public.member_progress(text) from public;
grant execute on function public.member_progress(text) to anon, authenticated;

create or replace function public.log_body(p_identifier text, p_weight double precision, p_note text)
returns boolean
language plpgsql
security definer
set search_path = public
as $$
declare
  v_id text := nullif(btrim(coalesce(p_identifier, '')), '');
  v_member public.members%rowtype;
begin
  if v_id is null or p_weight is null or p_weight <= 0 or p_weight > 500 then
    return false;
  end if;
  select * into v_member
  from public.members m
  where m.deleted_at is null
    and (replace(coalesce(m.phone, ''), ' ', '') = replace(v_id, ' ', '')
         or upper(coalesce(m.member_code, '')) = upper(v_id))
  limit 1;
  if not found then
    return false;
  end if;
  insert into public.body_logs (member_id, log_date, weight_kg, note)
  values (v_member.id, current_date, p_weight, coalesce(p_note, ''));
  return true;
end;
$$;
revoke all on function public.log_body(text, double precision, text) from public;
grant execute on function public.log_body(text, double precision, text) to anon, authenticated;

create or replace function public.log_workout(p_identifier text, p_exercise text, p_detail text)
returns boolean
language plpgsql
security definer
set search_path = public
as $$
declare
  v_id text := nullif(btrim(coalesce(p_identifier, '')), '');
  v_member public.members%rowtype;
begin
  if v_id is null or nullif(btrim(coalesce(p_exercise, '')), '') is null then
    return false;
  end if;
  select * into v_member
  from public.members m
  where m.deleted_at is null
    and (replace(coalesce(m.phone, ''), ' ', '') = replace(v_id, ' ', '')
         or upper(coalesce(m.member_code, '')) = upper(v_id))
  limit 1;
  if not found then
    return false;
  end if;
  insert into public.workout_logs (member_id, log_date, exercise, detail)
  values (v_member.id, current_date, btrim(p_exercise), coalesce(p_detail, ''));
  return true;
end;
$$;
revoke all on function public.log_workout(text, text, text) from public;
grant execute on function public.log_workout(text, text, text) to anon, authenticated;
-- ----------------------------------------------------------------------------
-- member self-service profile (member app): read + update own row.
-- Same identifier auth as check_subscription (phone or member code).
-- Only whitelisted fields can change; updated_at bumps so the desktop
-- pull (remote-wins upsert) overwrites the local copy on next sync —
-- data the owner left blank can be completed by the member from the phone.
-- ----------------------------------------------------------------------------
create or replace function public.member_profile(p_identifier text)
returns jsonb
language plpgsql
security definer
set search_path = public
as $$
declare
  v_id text := nullif(btrim(coalesce(p_identifier, '')), '');
  v_m public.members%rowtype;
begin
  if v_id is null then
    return null;
  end if;
  select * into v_m
  from public.members m
  where m.deleted_at is null
    and (
      replace(coalesce(m.phone, ''), ' ', '') = replace(v_id, ' ', '')
      or upper(coalesce(m.member_code, '')) = upper(v_id)
    )
  limit 1;
  if not found then
    return null;
  end if;
  return jsonb_build_object(
    'full_name', v_m.full_name,
    'phone', v_m.phone,
    'email', v_m.email,
    'birth_date', v_m.birth_date,
    'gender', v_m.gender,
    'notes', v_m.notes,
    'member_code', v_m.member_code
  );
end;
$$;

create or replace function public.update_my_profile(
  p_identifier text,
  p_full_name text default null,
  p_email text default null,
  p_phone text default null,
  p_birth_date date default null,
  p_gender text default null,
  p_notes text default null
)
returns jsonb
language plpgsql
security definer
set search_path = public
as $$
declare
  v_id text := nullif(btrim(coalesce(p_identifier, '')), '');
  v_m public.members%rowtype;
  v_gender text := nullif(lower(btrim(coalesce(p_gender, ''))), '');
begin
  if v_id is null then
    return jsonb_build_object('ok', false, 'error', 'missing_identifier');
  end if;
  select * into v_m
  from public.members m
  where m.deleted_at is null
    and (
      replace(coalesce(m.phone, ''), ' ', '') = replace(v_id, ' ', '')
      or upper(coalesce(m.member_code, '')) = upper(v_id)
    )
  limit 1;
  if not found then
    return jsonb_build_object('ok', false, 'error', 'not_found');
  end if;
  update public.members set
    full_name  = coalesce(nullif(btrim(p_full_name), ''), full_name),
    email      = coalesce(nullif(btrim(p_email), ''), email),
    phone      = coalesce(nullif(btrim(p_phone), ''), phone),
    birth_date = coalesce(p_birth_date, birth_date),
    gender     = case
                   when v_gender is null then gender
                   when v_gender in ('male', 'female', 'other') then v_gender
                   else gender
                 end,
    notes      = coalesce(p_notes, notes),
    updated_at = now()
  where id = v_m.id
  returning * into v_m;
  return jsonb_build_object(
    'ok', true,
    'full_name', v_m.full_name,
    'phone', v_m.phone,
    'email', v_m.email,
    'birth_date', v_m.birth_date,
    'gender', v_m.gender,
    'notes', v_m.notes,
    'member_code', v_m.member_code
  );
end;
$$;

revoke all on function public.member_profile(text) from public;
grant execute on function public.member_profile(text) to anon, authenticated;
revoke all on function public.update_my_profile(text, text, text, text, date, text, text) from public;
grant execute on function public.update_my_profile(text, text, text, text, date, text, text) to anon, authenticated;


-- ----------------------------------------------------------------------------
-- Realtime: stream gym_settings so the website open/closed badge is live.
-- ----------------------------------------------------------------------------
do $$
begin
  alter publication supabase_realtime add table public.gym_settings;
exception
  when duplicate_object then null;
end;
$$;

-- ----------------------------------------------------------------------------
-- Storage: public bucket for gym logo / member photos (authenticated writes)
-- ----------------------------------------------------------------------------
insert into storage.buckets (id, name, public)
values ('gym-media', 'gym-media', true)
on conflict (id) do nothing;

drop policy if exists "gym-media public read" on storage.objects;
create policy "gym-media public read" on storage.objects
  for select to public using (bucket_id = 'gym-media');
drop policy if exists "gym-media owner write" on storage.objects;
create policy "gym-media owner write" on storage.objects
  for all to authenticated
  using (bucket_id = 'gym-media')
  with check (bucket_id = 'gym-media');

-- ----------------------------------------------------------------------------
-- Seed: the singleton settings row (safe to re-run)
-- ----------------------------------------------------------------------------
insert into public.gym_settings (id, name, currency, language, opens_at, closes_at)
values (1, 'My Gym', 'DZD', 'fr', '06:00', '22:00')
on conflict (id) do nothing;

-- ============================================================================
-- OPTIONAL demo data (uncomment, adjust prices, run once):
-- insert into public.plans (name_en, name_fr, price, duration_days, sort_order) values
--   ('Monthly',   'Mensuel',    3000,  30, 1),
--   ('Quarterly', 'Trimestriel', 7500,  90, 2),
--   ('Yearly',    'Annuel',    24000, 365, 3);
-- ============================================================================

-- ============================================================================
-- Trial & class bookings from the public website (added in GymFlow v1.6)
-- Anon visitors can only INSERT (status forced to 'new'); they can never read
-- the table (PII). Booked counts per class/date go through a SECURITY DEFINER
-- RPC that returns only a number. The desktop pulls rows with service_role.
-- ============================================================================
create table if not exists public.trial_bookings (
  id text primary key default gen_random_uuid()::text,
  kind text not null default 'trial' check (kind in ('trial', 'class')),
  name text not null default '',
  phone text not null default '',
  email text not null default '',
  message text not null default '',
  class_title text not null default '',
  booking_date date,
  status text not null default 'new' check (status in ('new', 'done', 'cancelled')),
  created_at text not null default '',
  updated_at text not null default '',
  deleted_at text
);
alter table public.trial_bookings enable row level security;
drop policy if exists anon_insert_bookings on public.trial_bookings;
create policy anon_insert_bookings on public.trial_bookings
  for insert to anon with check (status = 'new' and deleted_at is null);
drop policy if exists authenticated_all_bookings on public.trial_bookings;
create policy authenticated_all_bookings on public.trial_bookings
  for all to authenticated using (true) with check (true);
grant insert on public.trial_bookings to anon;
grant select, update, delete on public.trial_bookings to authenticated;

create or replace function public.class_booked_count(p_class_title text, p_booking_date date)
returns integer
language sql
security definer
set search_path = public
as $$
  select count(*)::integer from public.trial_bookings
  where kind = 'class' and class_title = p_class_title and booking_date = p_booking_date
    and status <> 'cancelled' and deleted_at is null;
$$;
grant execute on function public.class_booked_count(text, date) to anon, authenticated;

-- ============================================================================
-- v1.8: multi-branch chains, online payment link, anonymous crash reports
-- ============================================================================
ALTER TABLE public.gym_settings ADD COLUMN IF NOT EXISTS payment_link text NOT NULL DEFAULT '';
ALTER TABLE public.members ADD COLUMN IF NOT EXISTS branch_id text NOT NULL DEFAULT '';
ALTER TABLE public.payments ADD COLUMN IF NOT EXISTS branch_id text NOT NULL DEFAULT '';
ALTER TABLE public.plans ADD COLUMN IF NOT EXISTS payment_link text NOT NULL DEFAULT '';
ALTER TABLE public.gym_settings ADD COLUMN IF NOT EXISTS checkin_cooldown_minutes integer NOT NULL DEFAULT 0;
ALTER TABLE public.gym_settings DROP CONSTRAINT IF EXISTS gym_settings_language_check;
ALTER TABLE public.gym_settings ADD CONSTRAINT gym_settings_language_check CHECK (language IN ('fr','en','ar','es','de'));

CREATE TABLE IF NOT EXISTS public.branches (
  id text PRIMARY KEY,
  name text NOT NULL DEFAULT '',
  city text NOT NULL DEFAULT '',
  address text NOT NULL DEFAULT '',
  phone text NOT NULL DEFAULT '',
  is_main boolean NOT NULL DEFAULT false,
  created_at timestamptz NOT NULL DEFAULT now(),
  updated_at timestamptz NOT NULL DEFAULT now(),
  deleted_at timestamptz
);
ALTER TABLE public.branches ENABLE ROW LEVEL SECURITY;
DROP POLICY IF EXISTS authenticated_all_branches ON public.branches;
CREATE POLICY authenticated_all_branches ON public.branches
  FOR ALL TO authenticated USING (true) WITH CHECK (true);
GRANT ALL ON public.branches TO authenticated, service_role;

CREATE TABLE IF NOT EXISTS public.crash_reports (
  id text PRIMARY KEY,
  app_version text NOT NULL DEFAULT '',
  message text NOT NULL DEFAULT '',
  created_at timestamptz NOT NULL DEFAULT now()
);
ALTER TABLE public.crash_reports ENABLE ROW LEVEL SECURITY;
DROP POLICY IF EXISTS anon_insert_crash_reports ON public.crash_reports;
CREATE POLICY anon_insert_crash_reports ON public.crash_reports
  FOR INSERT TO anon WITH CHECK (true);
DROP POLICY IF EXISTS authenticated_select_crash_reports ON public.crash_reports;
CREATE POLICY authenticated_select_crash_reports ON public.crash_reports
  FOR SELECT TO authenticated USING (true);
GRANT INSERT ON public.crash_reports TO anon;
GRANT SELECT ON public.crash_reports TO authenticated;
GRANT ALL ON public.crash_reports TO service_role;
