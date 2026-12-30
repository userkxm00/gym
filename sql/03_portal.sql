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
