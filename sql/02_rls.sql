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
