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
