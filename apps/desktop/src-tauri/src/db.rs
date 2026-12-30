//! Local SQLite storage. The shape mirrors `sql/01_schema.sql` (Postgres) so the
//! sync engine is a straight column-for-column copy.

use chrono::{Local, SecondsFormat, Utc};
use rusqlite::{Connection, OptionalExtension};
use std::path::Path;
use uuid::Uuid;

pub const SCHEMA: &str = r#"
create table if not exists meta (
  key   text primary key,
  value text not null
);

-- local owner credentials (never synced)
create table if not exists users (
  id            text primary key,
  email         text not null unique,
  full_name     text not null,
  password_hash text not null,
  role          text not null default 'owner',
  created_at    text not null
);

create table if not exists gyms (
  id             text primary key,
  owner_id       text,
  name           text not null,
  slug           text not null,
  logo_url       text,
  phone          text,
  address        text,
  city           text,
  country        text not null default 'DZ',
  timezone       text not null default 'Africa/Algiers',
  currency       text not null default 'DZD',
  open_time      text not null default '06:00',
  close_time     text not null default '23:00',
  status_mode    text not null default 'auto',
  is_open        integer not null default 0,
  open_days      text not null default '1,2,3,4,5,6,7',
  notice         text,
  theme          text not null default '{}',
  portal_enabled integer not null default 1,
  created_at     text not null default '',
  updated_at     text not null default '',
  dirty          integer not null default 1,
  deleted_at     text
);

create table if not exists members (
  id         text primary key,
  gym_id     text not null,
  code       text not null,
  full_name  text not null,
  phone      text,
  email      text,
  gender     text,
  birth_date text,
  photo_url  text,
  goal       text,
  notes      text,
  status     text not null default 'active',
  created_at text not null default '',
  updated_at text not null default '',
  dirty      integer not null default 1,
  deleted_at text
);
create index if not exists members_gym_idx on members (gym_id);
create index if not exists members_name_idx on members (gym_id, full_name);

create table if not exists plans (
  id            text primary key,
  gym_id        text not null,
  name          text not null,
  kind          text not null default 'time',
  duration_days integer not null default 30,
  sessions      integer not null default 0,
  price         real not null default 0,
  description   text,
  color         text not null default '#10b981',
  active        integer not null default 1,
  sort          integer not null default 0,
  created_at    text not null default '',
  updated_at    text not null default '',
  dirty         integer not null default 1,
  deleted_at    text
);
create index if not exists plans_gym_idx on plans (gym_id);

create table if not exists subscriptions (
  id             text primary key,
  gym_id         text not null,
  member_id      text not null,
  plan_id        text,
  plan_name      text not null default '',
  start_date     text not null,
  end_date       text not null,
  sessions_total integer not null default 0,
  sessions_left  integer not null default 0,
  price          real not null default 0,
  discount       real not null default 0,
  paid_amount    real not null default 0,
  status         text not null default 'active',
  notes          text,
  created_at     text not null default '',
  updated_at     text not null default '',
  dirty          integer not null default 1,
  deleted_at     text
);
create index if not exists subs_member_idx on subscriptions (member_id, end_date desc);
create index if not exists subs_gym_idx on subscriptions (gym_id, end_date);

create table if not exists payments (
  id              text primary key,
  gym_id          text not null,
  member_id       text,
  subscription_id text,
  amount          real not null default 0,
  method          text not null default 'cash',
  note            text,
  paid_at         text not null default '',
  created_by      text,
  created_at      text not null default '',
  updated_at      text not null default '',
  dirty           integer not null default 1,
  deleted_at      text
);
create index if not exists payments_gym_idx on payments (gym_id, paid_at desc);

create table if not exists expenses (
  id         text primary key,
  gym_id     text not null,
  title      text not null,
  category   text not null default 'general',
  amount     real not null default 0,
  spent_at   text not null default '',
  note       text,
  created_at text not null default '',
  updated_at text not null default '',
  dirty      integer not null default 1,
  deleted_at text
);

create table if not exists checkins (
  id         text primary key,
  gym_id     text not null,
  member_id  text not null,
  at         text not null default '',
  source     text not null default 'manual',
  created_at text not null default '',
  updated_at text not null default '',
  dirty      integer not null default 1,
  deleted_at text
);
create index if not exists checkins_gym_idx on checkins (gym_id, at desc);
create index if not exists checkins_member_idx on checkins (member_id, at desc);

create table if not exists announcements (
  id         text primary key,
  gym_id     text not null,
  title      text not null,
  body       text not null default '',
  pinned     integer not null default 0,
  published  integer not null default 1,
  created_at text not null default '',
  updated_at text not null default '',
  dirty      integer not null default 1,
  deleted_at text
);

create table if not exists staff (
  id         text primary key,
  gym_id     text not null,
  full_name  text not null,
  email      text,
  phone      text,
  role       text not null default 'receptionist',
  active     integer not null default 1,
  created_at text not null default '',
  updated_at text not null default '',
  dirty      integer not null default 1,
  deleted_at text
);
"#;

pub fn open(path: &Path) -> rusqlite::Result<Connection> {
    let conn = Connection::open(path)?;
    conn.pragma_update(None, "journal_mode", "WAL").ok();
    conn.pragma_update(None, "foreign_keys", "ON").ok();
    conn.pragma_update(None, "synchronous", "NORMAL").ok();
    conn.execute_batch(SCHEMA)?;
    conn.execute(
        "insert into meta (key, value) values ('schema_version', '1')
         on conflict(key) do nothing",
        [],
    )?;
    Ok(conn)
}

pub fn now() -> String {
    Utc::now().to_rfc3339_opts(SecondsFormat::Secs, true)
}

pub fn today() -> String {
    Local::now().format("%Y-%m-%d").to_string()
}

pub fn uid() -> String {
    Uuid::new_v4().to_string()
}

pub fn get_setting(conn: &Connection, key: &str) -> Option<String> {
    conn.query_row("select value from meta where key = ?1", [key], |r| r.get::<_, String>(0))
        .optional()
        .ok()
        .flatten()
}

pub fn set_setting(conn: &Connection, key: &str, value: &str) -> rusqlite::Result<()> {
    conn.execute(
        "insert into meta (key, value) values (?1, ?2)
         on conflict(key) do update set value = excluded.value",
        rusqlite::params![key, value],
    )?;
    Ok(())
}

pub fn del_setting(conn: &Connection, key: &str) {
    let _ = conn.execute("delete from meta where key = ?1", [key]);
}

/// Adds `days` to a `YYYY-MM-DD` string without pulling in a date library API
/// mismatch risk: we parse with chrono and fall back to the original value.
pub fn add_days(date: &str, days: i64) -> String {
    use chrono::NaiveDate;
    match NaiveDate::parse_from_str(date, "%Y-%m-%d") {
        Ok(d) => (d + chrono::Duration::days(days)).format("%Y-%m-%d").to_string(),
        Err(_) => date.to_string(),
    }
}

/// Whole days from today until `date` (negative when the date is in the past).
pub fn days_left(date: &str) -> i64 {
    use chrono::NaiveDate;
    let today = NaiveDate::parse_from_str(&today(), "%Y-%m-%d");
    let target = NaiveDate::parse_from_str(date, "%Y-%m-%d");
    match (today, target) {
        (Ok(t), Ok(d)) => (d - t).num_days(),
        _ => 0,
    }
}
