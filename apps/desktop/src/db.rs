//! GymFlow local database (SQLite) — the offline source of truth.
//!
//! The schema mirrors `supabase/schema.sql` (same tables/columns) so rows can
//! be pushed/pulled as-is. Local-only tables: `app_users`, `sync_outbox`, `meta`.
//! Every mutation also writes an outbox operation for the sync engine and an
//! audit entry where it matters (money, deletions, freezes).

use chrono::{Datelike, Duration, Local, NaiveDate, Utc, NaiveDateTime};
use rusqlite::{params, Connection, OptionalExtension};
use serde_json::{json, Value};
use std::path::PathBuf;

pub type Res<T> = Result<T, String>;
fn err<T>(e: rusqlite::Error) -> Res<T> {
    Err(e.to_string())
}

/// %LOCALAPPDATA%/GymFlow (fallback: ./GymFlow)
pub fn app_data_dir() -> PathBuf {
    let base = dirs::data_local_dir().unwrap_or_else(|| PathBuf::from("."));
    base.join("GymFlow")
}

pub fn now_iso() -> String {
    Utc::now().format("%Y-%m-%dT%H:%M:%SZ").to_string()
}
pub fn today() -> NaiveDate {
    Local::now().date_naive()
}
pub fn today_str() -> String {
    today().format("%Y-%m-%d").to_string()
}
pub fn uid() -> String {
    uuid::Uuid::new_v4().to_string()
}
pub fn parse_date(s: &str) -> Option<NaiveDate> {
    NaiveDate::parse_from_str(s, "%Y-%m-%d").ok()
}
pub fn days_left(end: &str) -> i64 {
    match parse_date(end) {
        Some(d) => (d - today()).num_days(),
        None => 0,
    }
}

pub struct Db {
    pub conn: Connection,
}

// ---------------------------------------------------------------------------
// View structs returned to the UI layer
// ---------------------------------------------------------------------------
#[derive(Clone, Default)]
pub struct User {
    pub id: String,
    pub name: String,
    pub email: String,
    pub role: String, // "owner" | "staff"
    pub password_hash: String,
}

#[derive(Clone)]
pub struct Settings {
    pub id: i64,
    pub name: String,
    pub tagline_en: String,
    pub tagline_fr: String,
    pub logo_url: String,
    pub hero_image_url: String,
    pub primary_color: String,
    pub currency: String,
    pub language: String,
    pub timezone: String,
    pub opens_at: String,
    pub closes_at: String,
    pub is_open: bool,
    pub open_mode: String,
    pub address: String,
    pub phone: String,
    pub whatsapp: String,
    pub instagram: String,
    pub facebook: String,
    pub google_maps_url: String,
    pub updated_by_email: String,
    pub payment_link: String,
    pub checkin_cooldown_minutes: i64,
}

impl Default for Settings {
    fn default() -> Self {
        Settings {
            id: 1,
            name: "My Gym".into(),
            tagline_en: String::new(),
            tagline_fr: String::new(),
            logo_url: String::new(),
            hero_image_url: String::new(),
            primary_color: "#0EA5E9".into(),
            currency: "DZD".into(),
            language: "fr".into(),
            timezone: "Africa/Algiers".into(),
            opens_at: "06:00".into(),
            closes_at: "22:00".into(),
            is_open: false,
            open_mode: "auto".into(),
            address: String::new(),
            phone: String::new(),
            whatsapp: String::new(),
            instagram: String::new(),
            facebook: String::new(),
            google_maps_url: String::new(),
            updated_by_email: String::new(),
            payment_link: String::new(),
            checkin_cooldown_minutes: 0,
        }
    }
}

#[derive(Clone, Default)]
pub struct UserView {
    pub id: String,
    pub name: String,
    pub email: String,
    pub role: String, // owner | manager | staff
    pub active: bool,
}

#[derive(Clone, Default)]
pub struct MemberView {
    pub id: String,
    pub full_name: String,
    pub phone: String,
    pub email: String,
    pub member_code: String,
    pub status: String, // active | frozen | expired | none
    pub end_date: String,
    pub days_remaining: i64,
    pub plan_fr: String,
    pub plan_en: String,
    pub photo_url: String,
    pub branch_name: String,
}

#[derive(Clone, Default)]
pub struct Plan {
    pub id: String,
    pub name_fr: String,
    pub name_en: String,
    pub price: f64,
    pub duration_days: i64,
    pub sessions_count: i64, // 0 = unlimited
    pub payment_link: String,
}

#[derive(Clone, Default)]
pub struct SubView {
    pub id: String,
    pub member_id: String,
    pub member_name: String,
    pub plan_fr: String,
    pub plan_en: String,
    pub end_date: String,
    pub status: String,
    pub days_remaining: i64,
}

#[derive(Clone, Default)]
pub struct PaymentView {
    pub id: String,
    pub date: String,
    pub member_name: String,
    pub amount: f64,
    pub method: String,
    pub receipt_no: String,
}

#[derive(Clone, Default)]
pub struct AttendanceView {
    pub member_name: String,
    pub time: String,
    pub method: String,
}

#[derive(Clone, Default)]
pub struct TrainerView {
    pub id: String,
    pub full_name: String,
    pub specialty_fr: String,
    pub specialty_en: String,
}

#[derive(Clone, Default)]
pub struct ClassView {
    pub id: String,
    pub title_fr: String,
    pub title_en: String,
    pub trainer_name: String,
    pub day_of_week: i64, // 0=Mon..6=Sun
    pub start_time: String,
    pub end_time: String,
}

#[derive(Clone, Default)]
pub struct ProductView {
    pub id: String,
    pub name: String,
    pub price: f64,
    pub stock: i64,
}

#[derive(Clone, Default)]
pub struct ExpenseView {
    pub id: String,
    pub title: String,
    pub category: String,
    pub amount: f64,
    pub spent_at: String,
}

#[derive(Clone, Default)]
pub struct AnnouncementView {
    pub id: String,
    pub title_fr: String,
    pub title_en: String,
    pub body_fr: String,
    pub body_en: String,
    pub is_published: bool,
}

#[derive(Clone, Default)]
pub struct AuditLogView {
    pub actor: String,
    pub action: String,
    pub entity: String,
    pub entity_id: String,
    pub at: String,
}

#[derive(Clone, Default)]
pub struct BookingView {
    pub id: String,
    pub kind: String,
    pub name: String,
    pub phone: String,
    pub email: String,
    pub message: String,
    pub class_title: String,
    pub booking_date: String,
    pub status: String,
    pub created_at: String,
}

#[derive(Clone, Default)]
pub struct ProgramView {
    pub id: String,
    pub plan_id: String,
    pub title_fr: String,
    pub title_en: String,
    pub body_fr: String,
    pub body_en: String,
}

#[derive(Clone, Default)]
pub struct AtRiskView {
    pub id: String,
    pub name: String,
    pub phone: String,
    pub plan_fr: String,
    pub plan_en: String,
    pub end_date: String,
    pub last_seen: String,
}

#[derive(Clone, Default)]
pub struct BodyLogView {
    pub log_date: String,
    pub weight_kg: f64,
    pub note: String,
}

#[derive(Clone, Default)]
pub struct WorkoutLogView {
    pub log_date: String,
    pub exercise: String,
    pub detail: String,
}

#[derive(Clone, Default)]
pub struct Stats {
    pub revenue_today: f64,
    pub sales_today: f64,
    pub active_members: i64,
    pub expiring_today: i64,
    pub checkins_today: i64,
    pub chart: [f64; 7],
}

#[derive(Clone, Default)]
pub struct BranchView {
    pub id: String,
    pub name: String,
    pub city: String,
    pub is_main: bool,
    pub active: bool,
}

#[derive(Clone, Default)]
pub struct OutboxRow {
    pub id: i64,
    pub table_name: String,
    pub record_id: String,
    pub payload: String,
}

const SCHEMA: &str = r#"
CREATE TABLE IF NOT EXISTS gym_settings (
  id INTEGER PRIMARY KEY CHECK (id = 1),
  name TEXT NOT NULL DEFAULT 'My Gym', tagline_en TEXT NOT NULL DEFAULT '', tagline_fr TEXT NOT NULL DEFAULT '',
  logo_url TEXT NOT NULL DEFAULT '', hero_image_url TEXT NOT NULL DEFAULT '',
  primary_color TEXT NOT NULL DEFAULT '#0EA5E9', currency TEXT NOT NULL DEFAULT 'DZD',
  language TEXT NOT NULL DEFAULT 'fr', timezone TEXT NOT NULL DEFAULT 'Africa/Algiers',
  opens_at TEXT NOT NULL DEFAULT '06:00', closes_at TEXT NOT NULL DEFAULT '22:00',
  is_open INTEGER NOT NULL DEFAULT 0, open_mode TEXT NOT NULL DEFAULT 'auto',
  address TEXT NOT NULL DEFAULT '', phone TEXT NOT NULL DEFAULT '', whatsapp TEXT NOT NULL DEFAULT '',
  instagram TEXT NOT NULL DEFAULT '', facebook TEXT NOT NULL DEFAULT '', google_maps_url TEXT NOT NULL DEFAULT '',
  updated_by_email TEXT NOT NULL DEFAULT '', payment_link TEXT NOT NULL DEFAULT '',
  checkin_cooldown_minutes INTEGER NOT NULL DEFAULT 0,
  created_at TEXT NOT NULL DEFAULT '', updated_at TEXT NOT NULL DEFAULT ''
);
CREATE TABLE IF NOT EXISTS branches (
  id TEXT PRIMARY KEY, name TEXT NOT NULL DEFAULT '', city TEXT NOT NULL DEFAULT '',
  address TEXT NOT NULL DEFAULT '', phone TEXT NOT NULL DEFAULT '', is_main INTEGER NOT NULL DEFAULT 0,
  created_at TEXT NOT NULL DEFAULT '', updated_at TEXT NOT NULL DEFAULT '', deleted_at TEXT
);
CREATE TABLE IF NOT EXISTS app_users (
  id TEXT PRIMARY KEY, name TEXT NOT NULL DEFAULT '', email TEXT NOT NULL DEFAULT '',
  password_hash TEXT NOT NULL DEFAULT '', role TEXT NOT NULL DEFAULT 'staff',
  pin_hash TEXT NOT NULL DEFAULT '', is_active INTEGER NOT NULL DEFAULT 1,
  created_at TEXT NOT NULL DEFAULT ''
);
CREATE TABLE IF NOT EXISTS members (
  id TEXT PRIMARY KEY, full_name TEXT NOT NULL, phone TEXT, email TEXT, birth_date TEXT,
  gender TEXT, photo_url TEXT NOT NULL DEFAULT '', medical_notes TEXT NOT NULL DEFAULT '',
  notes TEXT NOT NULL DEFAULT '', member_code TEXT UNIQUE, branch_id TEXT NOT NULL DEFAULT '',
  created_at TEXT NOT NULL DEFAULT '', updated_at TEXT NOT NULL DEFAULT '', deleted_at TEXT
);
CREATE TABLE IF NOT EXISTS plans (
  id TEXT PRIMARY KEY, name_en TEXT NOT NULL, name_fr TEXT NOT NULL,
  description_en TEXT NOT NULL DEFAULT '', description_fr TEXT NOT NULL DEFAULT '',
  price REAL NOT NULL DEFAULT 0, duration_days INTEGER NOT NULL DEFAULT 30, sessions_count INTEGER,
  is_active INTEGER NOT NULL DEFAULT 1, sort_order INTEGER NOT NULL DEFAULT 0,
  payment_link TEXT NOT NULL DEFAULT '',
  created_at TEXT NOT NULL DEFAULT '', updated_at TEXT NOT NULL DEFAULT '', deleted_at TEXT
);
CREATE TABLE IF NOT EXISTS subscriptions (
  id TEXT PRIMARY KEY, member_id TEXT NOT NULL REFERENCES members(id), plan_id TEXT REFERENCES plans(id),
  price_snapshot REAL NOT NULL DEFAULT 0, start_date TEXT NOT NULL, end_date TEXT NOT NULL,
  status TEXT NOT NULL DEFAULT 'active', frozen_from TEXT, frozen_days INTEGER NOT NULL DEFAULT 0,
  notes TEXT NOT NULL DEFAULT '',
  created_at TEXT NOT NULL DEFAULT '', updated_at TEXT NOT NULL DEFAULT '', deleted_at TEXT
);
CREATE TABLE IF NOT EXISTS payments (
  id TEXT PRIMARY KEY, subscription_id TEXT REFERENCES subscriptions(id), member_id TEXT REFERENCES members(id),
  amount REAL NOT NULL, method TEXT NOT NULL DEFAULT 'cash', paid_at TEXT NOT NULL DEFAULT '',
  receipt_no TEXT UNIQUE, recorded_by_email TEXT, note TEXT NOT NULL DEFAULT '',
  created_at TEXT NOT NULL DEFAULT '', updated_at TEXT NOT NULL DEFAULT '', deleted_at TEXT
);
CREATE TABLE IF NOT EXISTS attendance (
  id TEXT PRIMARY KEY, member_id TEXT NOT NULL REFERENCES members(id), checked_at TEXT NOT NULL DEFAULT '',
  method TEXT NOT NULL DEFAULT 'manual', recorded_by_email TEXT,
  created_at TEXT NOT NULL DEFAULT '', updated_at TEXT NOT NULL DEFAULT '', deleted_at TEXT
);
CREATE TABLE IF NOT EXISTS trainers (
  id TEXT PRIMARY KEY, full_name TEXT NOT NULL, photo_url TEXT NOT NULL DEFAULT '',
  specialties_en TEXT NOT NULL DEFAULT '', specialties_fr TEXT NOT NULL DEFAULT '',
  bio_en TEXT NOT NULL DEFAULT '', bio_fr TEXT NOT NULL DEFAULT '',
  is_active INTEGER NOT NULL DEFAULT 1, sort_order INTEGER NOT NULL DEFAULT 0,
  created_at TEXT NOT NULL DEFAULT '', updated_at TEXT NOT NULL DEFAULT '', deleted_at TEXT
);
CREATE TABLE IF NOT EXISTS classes (
  id TEXT PRIMARY KEY, trainer_id TEXT REFERENCES trainers(id), title_en TEXT NOT NULL, title_fr TEXT NOT NULL,
  day_of_week INTEGER NOT NULL DEFAULT 0, start_time TEXT NOT NULL DEFAULT '10:00', end_time TEXT NOT NULL DEFAULT '11:00',
  capacity INTEGER, room TEXT NOT NULL DEFAULT '', is_active INTEGER NOT NULL DEFAULT 1,
  created_at TEXT NOT NULL DEFAULT '', updated_at TEXT NOT NULL DEFAULT '', deleted_at TEXT
);
CREATE TABLE IF NOT EXISTS products (
  id TEXT PRIMARY KEY, name TEXT NOT NULL, sku TEXT UNIQUE, price REAL NOT NULL DEFAULT 0,
  cost_price REAL, stock INTEGER NOT NULL DEFAULT 0, is_active INTEGER NOT NULL DEFAULT 1,
  created_at TEXT NOT NULL DEFAULT '', updated_at TEXT NOT NULL DEFAULT '', deleted_at TEXT
);
CREATE TABLE IF NOT EXISTS sales (
  id TEXT PRIMARY KEY, total REAL NOT NULL DEFAULT 0, method TEXT NOT NULL DEFAULT 'cash',
  sold_at TEXT NOT NULL DEFAULT '', recorded_by_email TEXT,
  created_at TEXT NOT NULL DEFAULT '', updated_at TEXT NOT NULL DEFAULT '', deleted_at TEXT
);
CREATE TABLE IF NOT EXISTS sale_items (
  id TEXT PRIMARY KEY, sale_id TEXT NOT NULL REFERENCES sales(id), product_id TEXT REFERENCES products(id),
  product_name TEXT NOT NULL DEFAULT '', unit_price REAL NOT NULL DEFAULT 0, quantity INTEGER NOT NULL DEFAULT 1,
  line_total REAL NOT NULL DEFAULT 0,
  created_at TEXT NOT NULL DEFAULT '', updated_at TEXT NOT NULL DEFAULT ''
);
CREATE TABLE IF NOT EXISTS expenses (
  id TEXT PRIMARY KEY, title TEXT NOT NULL, category TEXT NOT NULL DEFAULT 'other',
  amount REAL NOT NULL DEFAULT 0, spent_at TEXT NOT NULL DEFAULT '', note TEXT NOT NULL DEFAULT '',
  recorded_by_email TEXT,
  created_at TEXT NOT NULL DEFAULT '', updated_at TEXT NOT NULL DEFAULT '', deleted_at TEXT
);
CREATE TABLE IF NOT EXISTS announcements (
  id TEXT PRIMARY KEY, title_en TEXT NOT NULL, title_fr TEXT NOT NULL, body_en TEXT NOT NULL DEFAULT '',
  body_fr TEXT NOT NULL DEFAULT '', is_published INTEGER NOT NULL DEFAULT 0, published_at TEXT,
  expires_at TEXT,
  created_at TEXT NOT NULL DEFAULT '', updated_at TEXT NOT NULL DEFAULT '', deleted_at TEXT
);
CREATE TABLE IF NOT EXISTS programs (
  id TEXT PRIMARY KEY, plan_id TEXT,
  title_fr TEXT NOT NULL, title_en TEXT NOT NULL,
  body_fr TEXT NOT NULL DEFAULT '', body_en TEXT NOT NULL DEFAULT '',
  is_active INTEGER NOT NULL DEFAULT 1, sort_order INTEGER NOT NULL DEFAULT 0,
  created_at TEXT NOT NULL DEFAULT '', updated_at TEXT NOT NULL DEFAULT '', deleted_at TEXT
);
CREATE TABLE IF NOT EXISTS body_logs (
  id TEXT PRIMARY KEY, member_id TEXT NOT NULL,
  log_date TEXT NOT NULL DEFAULT '', weight_kg REAL NOT NULL DEFAULT 0,
  note TEXT NOT NULL DEFAULT '',
  created_at TEXT NOT NULL DEFAULT '', updated_at TEXT NOT NULL DEFAULT '', deleted_at TEXT
);
CREATE TABLE IF NOT EXISTS workout_logs (
  id TEXT PRIMARY KEY, member_id TEXT NOT NULL,
  log_date TEXT NOT NULL DEFAULT '', exercise TEXT NOT NULL DEFAULT '', detail TEXT NOT NULL DEFAULT '',
  created_at TEXT NOT NULL DEFAULT '', updated_at TEXT NOT NULL DEFAULT '', deleted_at TEXT
);
CREATE TABLE IF NOT EXISTS trial_bookings (
  id TEXT PRIMARY KEY, kind TEXT NOT NULL DEFAULT 'trial', name TEXT NOT NULL DEFAULT '',
  phone TEXT NOT NULL DEFAULT '', email TEXT NOT NULL DEFAULT '', message TEXT NOT NULL DEFAULT '',
  class_title TEXT NOT NULL DEFAULT '', booking_date TEXT NOT NULL DEFAULT '',
  status TEXT NOT NULL DEFAULT 'new', created_at TEXT NOT NULL DEFAULT '', updated_at TEXT NOT NULL DEFAULT '',
  deleted_at TEXT
);
CREATE TABLE IF NOT EXISTS audit_log (
  id TEXT PRIMARY KEY, actor_email TEXT, action TEXT NOT NULL, entity TEXT, entity_id TEXT,
  details TEXT NOT NULL DEFAULT '{}', created_at TEXT NOT NULL DEFAULT ''
);
CREATE TABLE IF NOT EXISTS sync_outbox (
  id INTEGER PRIMARY KEY AUTOINCREMENT, table_name TEXT NOT NULL, record_id TEXT NOT NULL,
  payload TEXT NOT NULL, created_at TEXT NOT NULL DEFAULT '', synced_at TEXT
);
CREATE TABLE IF NOT EXISTS meta (key TEXT PRIMARY KEY, value TEXT NOT NULL DEFAULT '');
CREATE INDEX IF NOT EXISTS idx_members_phone ON members(phone) WHERE deleted_at IS NULL;
CREATE INDEX IF NOT EXISTS idx_subs_member ON subscriptions(member_id) WHERE deleted_at IS NULL;
CREATE INDEX IF NOT EXISTS idx_payments_date ON payments(paid_at) WHERE deleted_at IS NULL;
CREATE INDEX IF NOT EXISTS idx_attendance_date ON attendance(checked_at) WHERE deleted_at IS NULL;
"#;

/// Idempotent column migrations for databases created by older versions.
fn migrate(conn: &Connection) {
    let cols: &[(&str, &str, &str)] = &[
        ("gym_settings", "payment_link", "TEXT NOT NULL DEFAULT ''"),
        ("members", "branch_id", "TEXT NOT NULL DEFAULT ''"),
        ("payments", "branch_id", "TEXT NOT NULL DEFAULT ''"),
        ("plans", "payment_link", "TEXT NOT NULL DEFAULT ''"),
        ("gym_settings", "checkin_cooldown_minutes", "INTEGER NOT NULL DEFAULT 0"),
    ];
    for (table, col, ddl) in cols {
        let sql = format!("SELECT COUNT(*) FROM pragma_table_info('{table}') WHERE name='{col}'");
        let exists: i64 = conn.query_row(&sql, [], |r| r.get(0)).unwrap_or(1);
        if exists == 0 {
            let _ = conn.execute(&format!("ALTER TABLE {table} ADD COLUMN {col} {ddl}"), []);
        }
    }
}

impl Db {
    pub fn open() -> Res<Db> {
        let dir = app_data_dir();
        std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
        let path = dir.join("gymflow.db");
        let conn = Connection::open(&path).map_err(|e| e.to_string())?;
        conn.execute_batch(
            "PRAGMA journal_mode=WAL; PRAGMA busy_timeout=5000; PRAGMA foreign_keys=ON; PRAGMA synchronous=NORMAL;",
        )
        .map_err(|e| e.to_string())?;
        conn.execute_batch(SCHEMA).map_err(|e| e.to_string())?;
        migrate(&conn);
        Ok(Db { conn })
    }

    pub fn db_path() -> PathBuf {
        app_data_dir().join("gymflow.db")
    }

    /// Fast integrity check on a live connection (true when SQLite says "ok").
    pub fn integrity_ok(&self) -> bool {
        let check: Result<String, _> = self
            .conn
            .query_row("PRAGMA integrity_check", [], |r| r.get(0));
        matches!(check, Ok(v) if v == "ok")
    }

    /// Validate a backup file before restoring it: must be a readable SQLite
    /// database passing integrity_check and containing the gym tables.
    pub fn validate_backup(path: &std::path::Path) -> Result<(), String> {
        let conn = Connection::open_with_flags(
            path,
            rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY,
        )
        .map_err(|e| format!("not a database: {e}"))?;
        let check: String = conn
            .query_row("PRAGMA integrity_check", [], |r| r.get(0))
            .map_err(|e| e.to_string())?;
        if check != "ok" {
            return Err(format!("integrity_check failed: {check}"));
        }
        let n: i64 = conn
            .query_row(
                "SELECT COUNT(*) FROM sqlite_master WHERE type='table' AND name='members'",
                [],
                |r| r.get(0),
            )
            .map_err(|e| e.to_string())?;
        if n == 0 {
            return Err("missing gym tables".to_string());
        }
        Ok(())
    }

    // -- meta ---------------------------------------------------------------
    pub fn meta_get(&self, key: &str) -> Option<String> {
        self.conn
            .query_row("SELECT value FROM meta WHERE key=?1", params![key], |r| r.get(0))
            .optional()
            .ok()
            .flatten()
    }
    pub fn meta_set(&self, key: &str, value: &str) -> Res<()> {
        self.conn
            .execute(
                "INSERT INTO meta(key,value) VALUES(?1,?2) ON CONFLICT(key) DO UPDATE SET value=excluded.value",
                params![key, value],
            )
            .map_err(|e| e.to_string())?;
        Ok(())
    }

    // -- users --------------------------------------------------------------
    pub fn has_owner(&self) -> bool {
        let n: i64 = self
            .conn
            .query_row("SELECT COUNT(*) FROM app_users WHERE role='owner'", [], |r| r.get(0))
            .unwrap_or(0);
        n > 0
    }

    /// Erase EVERYTHING (forgotten-password escape hatch): drop all tables
    /// and recreate the schema. The app returns to first-run setup.
    pub fn wipe_all(&self) -> Res<()> {
        const TABLES: &[&str] = &[
            "sale_items", "sales", "attendance", "payments", "subscriptions",
            "classes", "trainers", "members", "expenses", "announcements",
            "audit_log", "sync_outbox", "plans", "app_users", "gym_settings", "meta",
        ];
        let mut sql = String::new();
        for tbl in TABLES {
            sql.push_str(&format!("DROP TABLE IF EXISTS {tbl};"));
        }
        self.conn.execute_batch(&sql).map_err(|e| e.to_string())?;
        self.conn.execute_batch(SCHEMA).map_err(|e| e.to_string())?;
        Ok(())
    }

    pub fn create_user(&self, name: &str, email: &str, password_hash: &str, role: &str, pin_hash: &str) -> Res<String> {
        let id = uid();
        self.conn
            .execute(
                "INSERT INTO app_users(id,name,email,password_hash,role,pin_hash,created_at) VALUES(?1,?2,?3,?4,?5,?6,?7)",
                params![id, name, email, password_hash, role, pin_hash, now_iso()],
            )
            .map_err(|e| e.to_string())?;
        Ok(id)
    }

    pub fn user_by_email(&self, email: &str) -> Option<User> {
        self.conn
            .query_row(
                "SELECT id,name,email,role,password_hash FROM app_users WHERE lower(email)=lower(?1) AND is_active=1",
                params![email.trim()],
                |r| {
                    Ok(User {
                        id: r.get(0)?,
                        name: r.get(1)?,
                        email: r.get(2)?,
                        role: r.get(3)?,
                        password_hash: r.get(4)?,
                    })
                },
            )
            .optional()
            .ok()
            .flatten()
    }

    pub fn staff_users(&self) -> Vec<User> {
        let mut stmt = match self.conn.prepare(
            "SELECT id,name,email,role,password_hash FROM app_users WHERE role IN ('staff','manager') AND is_active=1 ORDER BY name",
        ) {
            Ok(s) => s,
            Err(_) => return Vec::new(),
        };
        let rows = stmt.query_map([], |r| {
            Ok(User {
                id: r.get(0)?,
                name: r.get(1)?,
                email: r.get(2)?,
                role: r.get(3)?,
                password_hash: r.get(4)?,
            })
        });
        match rows {
            Ok(rows) => rows.filter_map(|r| r.ok()).collect(),
            Err(_) => Vec::new(),
        }
    }

    pub fn list_users(&self) -> Vec<UserView> {
        let mut stmt = match self.conn.prepare(
            "SELECT id,name,email,role,is_active FROM app_users ORDER BY CASE role WHEN 'owner' THEN 0 WHEN 'manager' THEN 1 ELSE 2 END, name",
        ) {
            Ok(s) => s,
            Err(_) => return Vec::new(),
        };
        let rows = stmt.query_map([], |r| {
            Ok(UserView {
                id: r.get(0)?,
                name: r.get(1)?,
                email: r.get(2)?,
                role: r.get(3)?,
                active: r.get::<_, i64>(4).unwrap_or(1) != 0,
            })
        });
        match rows {
            Ok(rows) => rows.filter_map(|r| r.ok()).collect(),
            Err(_) => Vec::new(),
        }
    }

    pub fn set_user_active(&self, id: &str, active: bool) -> Res<()> {
        self.conn
            .execute(
                "UPDATE app_users SET is_active=?1 WHERE id=?2",
                params![if active { 1 } else { 0 }, id],
            )
            .map_err(|e| e.to_string())?;
        Ok(())
    }

    pub fn active_owner_count(&self) -> i64 {
        self.conn
            .query_row(
                "SELECT COUNT(*) FROM app_users WHERE role='owner' AND is_active=1",
                [],
                |r| r.get(0),
            )
            .unwrap_or(0)
    }

    pub fn pin_hash_of_staff(&self, user_id: &str) -> String {
        self.conn
            .query_row("SELECT pin_hash FROM app_users WHERE id=?1", params![user_id], |r| r.get(0))
            .optional()
            .ok()
            .flatten()
            .unwrap_or_default()
    }

    // -- outbox / audit -------------------------------------------------------
    fn outbox(&self, table_name: &str, record_id: &str, payload: &Value) -> Res<()> {
        self.conn
            .execute(
                "INSERT INTO sync_outbox(table_name,record_id,payload,created_at) VALUES(?1,?2,?3,?4)",
                params![table_name, record_id, payload.to_string(), now_iso()],
            )
            .map_err(|e| e.to_string())?;
        Ok(())
    }

    pub fn audit(&self, actor: &str, action: &str, entity: &str, entity_id: &str, details: &Value) -> Res<()> {
        let id = uid();
        self.conn
            .execute(
                "INSERT INTO audit_log(id,actor_email,action,entity,entity_id,details,created_at) VALUES(?1,?2,?3,?4,?5,?6,?7)",
                params![id, actor, action, entity, entity_id, details.to_string(), now_iso()],
            )
            .map_err(|e| e.to_string())?;
        let payload = json!({
            "id": id, "actor_email": actor, "action": action, "entity": entity,
            "entity_id": entity_id, "details": details, "created_at": now_iso()
        });
        let _ = self.outbox("audit_log", &id, &payload);
        Ok(())
    }

    pub fn pending_ops(&self) -> Vec<OutboxRow> {
        let mut stmt = match self.conn.prepare(
            "SELECT id,table_name,record_id,payload FROM sync_outbox WHERE synced_at IS NULL ORDER BY id LIMIT 500",
        ) {
            Ok(s) => s,
            Err(_) => return Vec::new(),
        };
        let rows = stmt.query_map([], |r| {
            Ok(OutboxRow {
                id: r.get(0)?,
                table_name: r.get(1)?,
                record_id: r.get(2)?,
                payload: r.get(3)?,
            })
        });
        match rows {
            Ok(rows) => rows.filter_map(|r| r.ok()).collect(),
            Err(_) => Vec::new(),
        }
    }

    pub fn mark_synced(&self, op_id: i64) {
        let _ = self.conn.execute(
            "UPDATE sync_outbox SET synced_at=?1 WHERE id=?2",
            params![now_iso(), op_id],
        );
    }

    // -- settings -------------------------------------------------------------
    pub fn get_settings(&self) -> Settings {
        let row = self.conn.query_row(
            "SELECT name,tagline_en,tagline_fr,logo_url,hero_image_url,primary_color,currency,language,timezone,opens_at,closes_at,is_open,open_mode,address,phone,whatsapp,instagram,facebook,google_maps_url,updated_by_email,payment_link,COALESCE(checkin_cooldown_minutes,0) FROM gym_settings WHERE id=1",
            [],
            |r| {
                Ok(Settings {
                    id: 1,
                    name: r.get(0)?,
                    tagline_en: r.get(1)?,
                    tagline_fr: r.get(2)?,
                    logo_url: r.get(3)?,
                    hero_image_url: r.get(4)?,
                    primary_color: r.get(5)?,
                    currency: r.get(6)?,
                    language: r.get(7)?,
                    timezone: r.get(8)?,
                    opens_at: r.get(9)?,
                    closes_at: r.get(10)?,
                    is_open: r.get::<_, i64>(11).unwrap_or(0) != 0,
                    open_mode: r.get(12)?,
                    address: r.get(13)?,
                    phone: r.get(14)?,
                    whatsapp: r.get(15)?,
                    instagram: r.get(16)?,
                    facebook: r.get(17)?,
                    google_maps_url: r.get(18)?,
                    updated_by_email: r.get(19)?,
                    payment_link: r.get(20)?,
                    checkin_cooldown_minutes: r.get(21)?,
                })
            },
        );
        match row {
            Ok(s) => s,
            Err(_) => {
                let s = Settings::default();
                let _ = self.save_settings(&s);
                s
            }
        }
    }

    fn settings_json(s: &Settings) -> Value {
        json!({
            "id": 1, "name": s.name, "tagline_en": s.tagline_en, "tagline_fr": s.tagline_fr,
            "logo_url": null_if_empty(&s.logo_url), "hero_image_url": null_if_empty(&s.hero_image_url),
            "primary_color": s.primary_color, "currency": s.currency, "language": s.language,
            "timezone": s.timezone, "opens_at": s.opens_at, "closes_at": s.closes_at,
            "is_open": s.is_open, "open_mode": s.open_mode, "address": s.address, "phone": s.phone,
            "whatsapp": s.whatsapp, "instagram": s.instagram, "facebook": s.facebook,
            "google_maps_url": s.google_maps_url,
            "updated_by_email": null_if_empty(&s.updated_by_email),
            "payment_link": null_if_empty(&s.payment_link),
            "checkin_cooldown_minutes": s.checkin_cooldown_minutes,
            "updated_at": now_iso()
        })
    }

    pub fn save_settings(&self, s: &Settings) -> Res<()> {
        self.conn
            .execute(
                "INSERT INTO gym_settings(id,name,tagline_en,tagline_fr,logo_url,hero_image_url,primary_color,currency,language,timezone,opens_at,closes_at,is_open,open_mode,address,phone,whatsapp,instagram,facebook,google_maps_url,updated_by_email,payment_link,created_at,updated_at,checkin_cooldown_minutes)
                 VALUES(1,?1,?2,?3,?4,?5,?6,?7,?8,?9,?10,?11,?12,?13,?14,?15,?16,?17,?18,?19,?20,?21,?22,?23,?24)
                 ON CONFLICT(id) DO UPDATE SET name=excluded.name,tagline_en=excluded.tagline_en,tagline_fr=excluded.tagline_fr,
                 logo_url=excluded.logo_url,hero_image_url=excluded.hero_image_url,primary_color=excluded.primary_color,
                 currency=excluded.currency,language=excluded.language,timezone=excluded.timezone,opens_at=excluded.opens_at,
                 closes_at=excluded.closes_at,is_open=excluded.is_open,open_mode=excluded.open_mode,address=excluded.address,
                 phone=excluded.phone,whatsapp=excluded.whatsapp,instagram=excluded.instagram,facebook=excluded.facebook,
                 google_maps_url=excluded.google_maps_url,updated_by_email=excluded.updated_by_email,payment_link=excluded.payment_link,updated_at=excluded.updated_at,checkin_cooldown_minutes=excluded.checkin_cooldown_minutes",
                params![
                    s.name, s.tagline_en, s.tagline_fr, s.logo_url, s.hero_image_url, s.primary_color, s.currency,
                    s.language, s.timezone, s.opens_at, s.closes_at, if s.is_open { 1 } else { 0 }, s.open_mode,
                    s.address, s.phone, s.whatsapp, s.instagram, s.facebook, s.google_maps_url, s.updated_by_email,
                    s.payment_link, now_iso(), now_iso(), s.checkin_cooldown_minutes
                ],
            )
            .map_err(|e| e.to_string())?;
        self.outbox("gym_settings", "1", &Self::settings_json(s))?;
        Ok(())
    }

    /// Effective open state right now (manual override wins over schedule).
    pub fn effective_is_open(s: &Settings) -> bool {
        if s.open_mode == "manual" {
            return s.is_open;
        }
        let t = Local::now().format("%H:%M").to_string();
        if s.opens_at <= s.closes_at {
            t >= s.opens_at && t < s.closes_at
        } else {
            // Overnight hours, e.g. 22:00 -> 02:00
            t >= s.opens_at || t < s.closes_at
        }
    }

    // -- members ----------------------------------------------------------------
    pub fn add_member(&self, full_name: &str, phone: &str, email: &str, actor: &str) -> Res<MemberView> {
        if full_name.trim().is_empty() {
            return Err("name required".into());
        }
        let id = uid();
        let code = format!("GF{}", uid().replace('-', "").chars().take(6).collect::<String>().to_uppercase());
        let branch = self.active_branch_id();
        self.conn
            .execute(
                "INSERT INTO members(id,full_name,phone,email,member_code,branch_id,created_at,updated_at) VALUES(?1,?2,?3,?4,?5,?6,?7,?7)",
                params![id, full_name.trim(), null_if_empty(phone), null_if_empty(email), code, branch, now_iso()],
            )
            .map_err(|e| e.to_string())?;
        let payload = json!({
            "id": id, "full_name": full_name.trim(), "phone": null_if_empty(phone), "email": null_if_empty(email),
            "birth_date": null, "gender": null, "photo_url": null, "medical_notes": "", "notes": "",
            "member_code": code, "branch_id": branch, "created_at": now_iso(), "updated_at": now_iso(), "deleted_at": null
        });
        self.outbox("members", &id, &payload)?;
        self.audit(actor, "member.create", "members", &id, &json!({"code": code}))?;
        self.member_view_by_id(&id)
    }

    fn member_view_query(&self, where_clause: &str, arg: Option<String>) -> Vec<MemberView> {
        let sql = format!(
            "SELECT m.id, m.full_name, COALESCE(m.phone,''), COALESCE(m.email,''), COALESCE(m.member_code,''),
                    COALESCE((SELECT s.status FROM subscriptions s WHERE s.member_id=m.id AND s.deleted_at IS NULL AND s.status<>'cancelled' ORDER BY s.end_date DESC LIMIT 1),'none'),
                    COALESCE((SELECT s.end_date FROM subscriptions s WHERE s.member_id=m.id AND s.deleted_at IS NULL AND s.status<>'cancelled' ORDER BY s.end_date DESC LIMIT 1),''),
                    COALESCE((SELECT p.name_fr FROM subscriptions s LEFT JOIN plans p ON p.id=s.plan_id WHERE s.member_id=m.id AND s.deleted_at IS NULL AND s.status<>'cancelled' ORDER BY s.end_date DESC LIMIT 1),''),
                    COALESCE((SELECT p.name_en FROM subscriptions s LEFT JOIN plans p ON p.id=s.plan_id WHERE s.member_id=m.id AND s.deleted_at IS NULL AND s.status<>'cancelled' ORDER BY s.end_date DESC LIMIT 1),''), COALESCE(m.photo_url,''), COALESCE((SELECT b.name FROM branches b WHERE b.id=m.branch_id AND b.deleted_at IS NULL),'')
             FROM members m WHERE m.deleted_at IS NULL {where_clause} ORDER BY m.full_name LIMIT 5000"
        );
        let mut stmt = match self.conn.prepare(&sql) {
            Ok(s) => s,
            Err(_) => return Vec::new(),
        };
        let map_row = |r: &rusqlite::Row| -> rusqlite::Result<MemberView> {
            let end_date: String = r.get(6)?;
            let raw_status: String = r.get(5)?;
            let status = if raw_status == "active" && !end_date.is_empty() && days_left(&end_date) < 0 {
                "expired".to_string()
            } else {
                raw_status
            };
            Ok(MemberView {
                id: r.get(0)?,
                full_name: r.get(1)?,
                phone: r.get(2)?,
                email: r.get(3)?,
                member_code: r.get(4)?,
                status,
                days_remaining: if end_date.is_empty() { 0 } else { days_left(&end_date) },
                end_date,
                plan_fr: r.get(7)?,
                plan_en: r.get(8)?,
                photo_url: r.get(9)?,
                branch_name: r.get(10)?,
            })
        };
        let rows = if let Some(a) = arg {
            stmt.query_map(params![a], map_row)
        } else {
            stmt.query_map([], map_row)
        };
        match rows {
            Ok(rows) => rows.filter_map(|r| r.ok()).collect(),
            Err(_) => Vec::new(),
        }
    }

    pub fn list_members(&self, search: &str) -> Vec<MemberView> {
        let q = search.trim();
        if q.is_empty() {
            self.member_view_query("", None)
        } else {
            self.member_view_query(
                "AND (m.full_name LIKE ?1 OR COALESCE(m.phone,'') LIKE ?1 OR COALESCE(m.member_code,'') LIKE ?1)",
                Some(format!("%{}%", q)),
            )
        }
    }

    pub fn latest_subscription_dates(&self, member_id: &str) -> Option<(String, String)> {
        self.conn
            .query_row(
                "SELECT start_date, end_date FROM subscriptions WHERE member_id=?1 AND deleted_at IS NULL ORDER BY end_date DESC LIMIT 1",
                params![member_id],
                |r| Ok((r.get(0)?, r.get(1)?)),
            )
            .ok()
    }

    pub fn latest_audit(&self, limit: i64) -> Vec<AuditLogView> {
        let mut stmt = match self.conn.prepare(
            "SELECT COALESCE(actor_email,''), action, COALESCE(entity,''), COALESCE(entity_id,''), created_at FROM audit_log ORDER BY created_at DESC, rowid DESC LIMIT ?1",
        ) {
            Ok(s) => s,
            Err(_) => return Vec::new(),
        };
        let rows = stmt.query_map(params![limit], |r| {
            Ok(AuditLogView {
                actor: r.get(0)?,
                action: r.get(1)?,
                entity: r.get(2)?,
                entity_id: r.get(3)?,
                at: r.get(4)?,
            })
        });
        match rows {
            Ok(it) => it.filter_map(|r| r.ok()).collect(),
            Err(_) => Vec::new(),
        }
    }

    pub fn list_bookings(&self) -> Vec<BookingView> {
        let mut stmt = match self.conn.prepare(
            "SELECT id, kind, name, phone, email, message, class_title, COALESCE(booking_date,''), status, created_at FROM trial_bookings WHERE deleted_at IS NULL ORDER BY created_at DESC, rowid DESC LIMIT 100",
        ) {
            Ok(s) => s,
            Err(_) => return Vec::new(),
        };
        let rows = stmt.query_map([], |r| {
            Ok(BookingView {
                id: r.get(0)?,
                kind: r.get(1)?,
                name: r.get(2)?,
                phone: r.get(3)?,
                email: r.get(4)?,
                message: r.get(5)?,
                class_title: r.get(6)?,
                booking_date: r.get(7)?,
                status: r.get(8)?,
                created_at: r.get(9)?,
            })
        });
        match rows {
            Ok(it) => it.filter_map(|r| r.ok()).collect(),
            Err(_) => Vec::new(),
        }
    }

    pub fn new_bookings_count(&self) -> i64 {
        self.conn
            .query_row(
                "SELECT COUNT(*) FROM trial_bookings WHERE deleted_at IS NULL AND status='new'",
                [],
                |r| r.get(0),
            )
            .unwrap_or(0)
    }

    pub fn set_booking_status(&self, id: &str, status: &str, actor: &str) -> Res<()> {
        self.conn
            .execute(
                "UPDATE trial_bookings SET status=?1, updated_at=?2 WHERE id=?3",
                params![status, now_iso(), id],
            )
            .map_err(|e| e.to_string())?;
        if let Some(b) = self.list_bookings().into_iter().find(|b| b.id == id) {
            let payload = json!({
                "id": b.id, "kind": b.kind, "name": b.name, "phone": b.phone, "email": b.email,
                "message": b.message, "class_title": b.class_title,
                "booking_date": null_if_empty(&b.booking_date), "status": b.status,
                "created_at": b.created_at, "updated_at": now_iso(), "deleted_at": null
            });
            self.outbox("trial_bookings", &b.id, &payload)?;
        }
        self.audit(actor, "booking.status", "trial_bookings", id, &json!({"status": status}))
    }

    pub fn low_stock_products(&self, threshold: i64) -> Vec<(String, String, i64)> {
        let mut stmt = match self.conn.prepare(
            "SELECT id, name, stock FROM products WHERE deleted_at IS NULL AND is_active=1 AND stock<=?1 ORDER BY stock ASC, name LIMIT 6",
        ) {
            Ok(s) => s,
            Err(_) => return Vec::new(),
        };
        let rows = stmt.query_map(params![threshold], |r| {
            Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?, r.get::<_, i64>(2)?))
        });
        match rows {
            Ok(it) => it.filter_map(|r| r.ok()).collect(),
            Err(_) => Vec::new(),
        }
    }

    fn member_payload(&self, id: &str) -> Res<Value> {
        let r = self
            .conn
            .query_row(
                "SELECT full_name, COALESCE(phone,''), COALESCE(email,''), COALESCE(birth_date,''), COALESCE(gender,''), COALESCE(photo_url,''), COALESCE(medical_notes,''), COALESCE(notes,''), COALESCE(member_code,''), created_at, updated_at FROM members WHERE id=?1",
                params![id],
                |row| {
                    Ok((
                        row.get::<_, String>(0)?,
                        row.get::<_, String>(1)?,
                        row.get::<_, String>(2)?,
                        row.get::<_, String>(3)?,
                        row.get::<_, String>(4)?,
                        row.get::<_, String>(5)?,
                        row.get::<_, String>(6)?,
                        row.get::<_, String>(7)?,
                        row.get::<_, String>(8)?,
                        row.get::<_, String>(9)?,
                        row.get::<_, String>(10)?,
                    ))
                },
            )
            .map_err(|e| e.to_string())?;
        Ok(json!({
            "id": id, "full_name": r.0, "phone": null_if_empty(&r.1), "email": null_if_empty(&r.2),
            "birth_date": null_if_empty(&r.3), "gender": null_if_empty(&r.4),
            "photo_url": null_if_empty(&r.5), "medical_notes": r.6, "notes": r.7,
            "member_code": r.8, "created_at": r.9, "updated_at": r.10, "deleted_at": null
        }))
    }

    pub fn set_member_photo(&self, member_id: &str, filename: &str, actor: &str) -> Res<()> {
        self.conn
            .execute(
                "UPDATE members SET photo_url=?1, updated_at=?2 WHERE id=?3",
                params![null_if_empty(filename), now_iso(), member_id],
            )
            .map_err(|e| e.to_string())?;
        let payload = self.member_payload(member_id)?;
        self.outbox("members", member_id, &payload)?;
        self.audit(actor, "member.photo", "members", member_id, &json!({"photo": filename}))
    }

    /// (remaining, total) for session-based plans; None = unlimited or no subscription.
    pub fn sessions_remaining(&self, member_id: &str) -> Option<(i64, i64)> {
        let sub: Option<(String, String, i64)> = self
            .conn
            .query_row(
                "SELECT s.start_date, s.end_date, COALESCE(p.sessions_count,0) FROM subscriptions s LEFT JOIN plans p ON p.id=s.plan_id WHERE s.member_id=?1 AND s.deleted_at IS NULL AND s.status<>'cancelled' ORDER BY s.end_date DESC LIMIT 1",
                params![member_id],
                |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
            )
            .optional()
            .ok()?;
        let (start, end, total) = sub?;
        if total <= 0 {
            return None;
        }
        let used: i64 = self
            .conn
            .query_row(
                "SELECT COUNT(*) FROM attendance WHERE member_id=?1 AND deleted_at IS NULL AND substr(checked_at,1,10) >= ?2 AND substr(checked_at,1,10) <= ?3",
                params![member_id, start, end],
                |r| r.get(0),
            )
            .unwrap_or(0);
        Some(((total - used).max(0), total))
    }

    /// Last N months (oldest first): ("YYYY-MM", revenue payments+sales).
    pub fn revenue_by_month(&self, months: i64) -> Vec<(String, f64)> {
        let mut stmt = match self.conn.prepare(
            "WITH RECURSIVE seq(n) AS (SELECT ?1 UNION ALL SELECT n-1 FROM seq WHERE n > 0)
             SELECT strftime('%Y-%m', date('now', '-'||n||' months')) AS k,
               COALESCE((SELECT SUM(amount) FROM payments WHERE deleted_at IS NULL AND strftime('%Y-%m', paid_at) = strftime('%Y-%m', date('now', '-'||n||' months'))),0)
               + COALESCE((SELECT SUM(total) FROM sales WHERE deleted_at IS NULL AND strftime('%Y-%m', sold_at) = strftime('%Y-%m', date('now', '-'||n||' months'))),0) AS v
             FROM seq ORDER BY k",
        ) {
            Ok(s) => s,
            Err(_) => return Vec::new(),
        };
        let rows = stmt.query_map(params![months - 1], |r| {
            Ok((r.get::<_, String>(0)?, r.get::<_, f64>(1)?))
        });
        match rows {
            Ok(it) => it.filter_map(|r| r.ok()).collect(),
            Err(_) => Vec::new(),
        }
    }

    pub fn top_products(&self, limit: i64) -> Vec<(String, i64, f64)> {
        let mut stmt = match self.conn.prepare(
            "SELECT product_name, SUM(quantity), SUM(line_total) FROM sale_items WHERE deleted_at IS NULL GROUP BY product_name ORDER BY 2 DESC LIMIT ?1",
        ) {
            Ok(s) => s,
            Err(_) => return Vec::new(),
        };
        let rows = stmt.query_map(params![limit], |r| {
            Ok((r.get::<_, String>(0)?, r.get::<_, i64>(1)?, r.get::<_, f64>(2)?))
        });
        match rows {
            Ok(it) => it.filter_map(|r| r.ok()).collect(),
            Err(_) => Vec::new(),
        }
    }

    /// (name_fr, name_en, count)
    pub fn top_plans(&self, limit: i64) -> Vec<(String, String, i64)> {
        let mut stmt = match self.conn.prepare(
            "SELECT COALESCE(p.name_fr,''), COALESCE(p.name_en,''), COUNT(*) FROM subscriptions s LEFT JOIN plans p ON p.id=s.plan_id WHERE s.deleted_at IS NULL GROUP BY p.id ORDER BY 3 DESC LIMIT ?1",
        ) {
            Ok(s) => s,
            Err(_) => return Vec::new(),
        };
        let rows = stmt.query_map(params![limit], |r| {
            Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?, r.get::<_, i64>(2)?))
        });
        match rows {
            Ok(it) => it.filter_map(|r| r.ok()).collect(),
            Err(_) => Vec::new(),
        }
    }

    pub fn staff_sales(&self, limit: i64) -> Vec<(String, f64)> {
        let mut stmt = match self.conn.prepare(
            "SELECT recorded_by_email, SUM(total) FROM sales WHERE deleted_at IS NULL AND recorded_by_email IS NOT NULL AND recorded_by_email<>'' GROUP BY recorded_by_email ORDER BY 2 DESC LIMIT ?1",
        ) {
            Ok(s) => s,
            Err(_) => return Vec::new(),
        };
        let rows = stmt.query_map(params![limit], |r| {
            Ok((r.get::<_, String>(0)?, r.get::<_, f64>(1)?))
        });
        match rows {
            Ok(it) => it.filter_map(|r| r.ok()).collect(),
            Err(_) => Vec::new(),
        }
    }

    pub fn list_sales_export(&self) -> Vec<(String, String, String, f64)> {
        let mut stmt = match self.conn.prepare(
            "SELECT sold_at, COALESCE(recorded_by_email,''), method, total FROM sales WHERE deleted_at IS NULL ORDER BY sold_at DESC LIMIT 1000",
        ) {
            Ok(s) => s,
            Err(_) => return Vec::new(),
        };
        let rows = stmt.query_map([], |r| {
            Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?, r.get::<_, String>(2)?, r.get::<_, f64>(3)?))
        });
        match rows {
            Ok(it) => it.filter_map(|r| r.ok()).collect(),
            Err(_) => Vec::new(),
        }
    }

    pub fn member_view_by_id(&self, id: &str) -> Res<MemberView> {
        let v = self.member_view_query("AND m.id=?1", Some(id.to_string()));
        v.into_iter().next().ok_or_else(|| "member not found".to_string())
    }

    pub fn soft_delete_member(&self, id: &str, actor: &str) -> Res<()> {
        self.conn
            .execute("UPDATE members SET deleted_at=?1, updated_at=?1 WHERE id=?2", params![now_iso(), id])
            .map_err(|e| e.to_string())?;
        let _ = self.outbox("members", id, &json!({"id": id, "deleted_at": now_iso(), "updated_at": now_iso()}));
        self.audit(actor, "member.delete", "members", id, &json!({}))?;
        Ok(())
    }

    // -- plans ------------------------------------------------------------------
    pub fn list_plans(&self) -> Vec<Plan> {
        let mut stmt = match self.conn.prepare(
            "SELECT id,name_fr,name_en,price,duration_days,COALESCE(sessions_count,0),COALESCE(payment_link,'') FROM plans WHERE deleted_at IS NULL AND is_active=1 ORDER BY sort_order, name_fr",
        ) {
            Ok(s) => s,
            Err(_) => return Vec::new(),
        };
        let rows = stmt.query_map([], |r| {
            Ok(Plan {
                id: r.get(0)?,
                name_fr: r.get(1)?,
                name_en: r.get(2)?,
                price: r.get(3)?,
                duration_days: r.get(4)?,
                sessions_count: r.get(5)?,
                payment_link: r.get(6)?,
            })
        });
        match rows {
            Ok(rows) => rows.filter_map(|r| r.ok()).collect(),
            Err(_) => Vec::new(),
        }
    }

    pub fn add_plan(&self, name_fr: &str, name_en: &str, price: f64, duration_days: i64, payment_link: &str, actor: &str) -> Res<String> {
        if name_fr.trim().is_empty() && name_en.trim().is_empty() {
            return Err("plan name required".into());
        }
        let id = uid();
        let fr = if name_fr.trim().is_empty() { name_en } else { name_fr };
        let en = if name_en.trim().is_empty() { name_fr } else { name_en };
        self.conn
            .execute(
                "INSERT INTO plans(id,name_fr,name_en,price,duration_days,sort_order,payment_link,created_at,updated_at) VALUES(?1,?2,?3,?4,?5,0,?6,?7,?7)",
                params![id, fr, en, price, duration_days.max(1), payment_link.trim(), now_iso()],
            )
            .map_err(|e| e.to_string())?;
        let payload = json!({
            "id": id, "name_fr": fr, "name_en": en, "description_fr": "", "description_en": "",
            "price": price, "duration_days": duration_days.max(1), "sessions_count": null, "payment_link": null_if_empty(payment_link),
            "is_active": true, "sort_order": 0, "created_at": now_iso(), "updated_at": now_iso(), "deleted_at": null
        });
        self.outbox("plans", &id, &payload)?;
        self.audit(actor, "plan.create", "plans", &id, &json!({"fr": fr, "en": en}))?;
        Ok(id)
    }

    /// Set (or clear) the online-payment URL synced to the website for one plan.
    pub fn set_plan_payment_link(&self, id: &str, payment_link: &str, actor: &str) -> Res<()> {
        let link = payment_link.trim();
        self.conn
            .execute("UPDATE plans SET payment_link=?2, updated_at=?3 WHERE id=?1", params![id, link, now_iso()])
            .map_err(|e| e.to_string())?;
        let payload = self.conn.query_row(
            "SELECT name_fr,name_en,COALESCE(description_fr,''),COALESCE(description_en,''),price,duration_days,sessions_count,is_active,sort_order,created_at,updated_at,COALESCE(payment_link,'') FROM plans WHERE id=?1",
            params![id],
            |r| {
                Ok(json!({
                    "id": id, "name_fr": r.get::<_, String>(0)?, "name_en": r.get::<_, String>(1)?,
                    "description_fr": r.get::<_, String>(2)?, "description_en": r.get::<_, String>(3)?,
                    "price": r.get::<_, f64>(4)?, "duration_days": r.get::<_, i64>(5)?,
                    "sessions_count": r.get::<_, Option<i64>>(6)?, "is_active": r.get::<_, i64>(7)? == 1,
                    "sort_order": r.get::<_, i64>(8)?, "payment_link": null_if_empty(&r.get::<_, String>(11)?),
                    "created_at": r.get::<_, String>(9)?, "updated_at": r.get::<_, String>(10)?, "deleted_at": null
                }))
            },
        ).map_err(|e| e.to_string())?;
        self.outbox("plans", id, &payload)?;
        self.audit(actor, "plan.payment_link", "plans", id, &json!({"payment_link": link}))?;
        Ok(())
    }

    // -- workout programs (Train-lite) -------------------------------------------
    pub fn list_programs(&self) -> Vec<ProgramView> {
        let mut stmt = match self.conn.prepare(
            "SELECT id,COALESCE(plan_id,''),title_fr,title_en,body_fr,body_en FROM programs WHERE deleted_at IS NULL ORDER BY sort_order, created_at",
        ) {
            Ok(s) => s,
            Err(_) => return Vec::new(),
        };
        let rows = stmt.query_map([], |r| {
            Ok(ProgramView {
                id: r.get(0)?,
                plan_id: r.get(1)?,
                title_fr: r.get(2)?,
                title_en: r.get(3)?,
                body_fr: r.get(4)?,
                body_en: r.get(5)?,
            })
        });
        match rows {
            Ok(rows) => rows.filter_map(|r| r.ok()).collect(),
            Err(_) => Vec::new(),
        }
    }

    pub fn add_program(&self, title_fr: &str, title_en: &str, body_fr: &str, body_en: &str, plan_id: &str, actor: &str) -> Res<String> {
        if title_fr.trim().is_empty() && title_en.trim().is_empty() {
            return Err("program title required".into());
        }
        let id = uid();
        let plan: Option<String> = if plan_id.trim().is_empty() { None } else { Some(plan_id.to_string()) };
        self.conn
            .execute(
                "INSERT INTO programs(id,plan_id,title_fr,title_en,body_fr,body_en,created_at,updated_at) VALUES(?1,?2,?3,?4,?5,?6,?7,?7)",
                params![id, plan, title_fr, title_en, body_fr, body_en, now_iso()],
            )
            .map_err(|e| e.to_string())?;
        let payload = json!({
            "id": id, "plan_id": plan, "title_fr": title_fr, "title_en": title_en,
            "body_fr": body_fr, "body_en": body_en, "is_active": true, "sort_order": 0,
            "created_at": now_iso(), "updated_at": now_iso(), "deleted_at": null
        });
        self.outbox("programs", &id, &payload)?;
        self.audit(actor, "program.create", "programs", &id, &json!({"fr": title_fr, "en": title_en}))?;
        Ok(id)
    }

    pub fn delete_program(&self, id: &str, actor: &str) -> Res<()> {
        self.conn
            .execute("UPDATE programs SET deleted_at=?2, updated_at=?2 WHERE id=?1", params![id, now_iso()])
            .map_err(|e| e.to_string())?;
        let payload = self.conn.query_row(
            "SELECT COALESCE(plan_id,''),title_fr,title_en,body_fr,body_en,created_at,deleted_at FROM programs WHERE id=?1",
            params![id],
            |r| {
                Ok(json!({
                    "id": id, "plan_id": null_if_empty(&r.get::<_, String>(0)?),
                    "title_fr": r.get::<_, String>(1)?, "title_en": r.get::<_, String>(2)?,
                    "body_fr": r.get::<_, String>(3)?, "body_en": r.get::<_, String>(4)?,
                    "is_active": false, "sort_order": 0,
                    "created_at": r.get::<_, String>(5)?, "updated_at": now_iso(),
                    "deleted_at": r.get::<_, String>(6)?
                }))
            },
        ).map_err(|e| e.to_string())?;
        self.outbox("programs", id, &payload)?;
        self.audit(actor, "program.delete", "programs", id, &json!({}))
    }

    /// Grow-lite: turn a website booking into a real member (one click).
    pub fn convert_booking(&self, booking_id: &str, actor: &str) -> Res<String> {
        let b = self
            .list_bookings()
            .into_iter()
            .find(|b| b.id == booking_id)
            .ok_or_else(|| "booking not found".to_string())?;
        let m = self.add_member(&b.name, &b.phone, &b.email, actor)?;
        self.set_booking_status(booking_id, "converted", actor)?;
        self.audit(actor, "booking.convert", "trial_bookings", booking_id, &json!({"member_id": m.id}))?;
        Ok(m.id)
    }

    /// Grow-lite: active members with no check-in in the last 14 days (win-back list).
    pub fn at_risk_members(&self) -> Vec<AtRiskView> {
        let mut stmt = match self.conn.prepare(
            "SELECT m.id, m.full_name, COALESCE(m.phone,''), COALESCE(p.name_fr,''), COALESCE(p.name_en,''), s.end_date,
                    COALESCE((SELECT MAX(a.checked_at) FROM attendance a WHERE a.member_id=m.id AND a.deleted_at IS NULL),'')
             FROM members m
             JOIN subscriptions s ON s.member_id=m.id AND s.deleted_at IS NULL AND s.status='active'
             LEFT JOIN plans p ON p.id=s.plan_id
             WHERE m.deleted_at IS NULL
               AND s.end_date = (SELECT MAX(s2.end_date) FROM subscriptions s2 WHERE s2.member_id=m.id AND s2.deleted_at IS NULL)
               AND NOT EXISTS (SELECT 1 FROM attendance a WHERE a.member_id=m.id AND a.deleted_at IS NULL AND date(a.checked_at) >= date('now','localtime','-14 days'))
             ORDER BY s.end_date ASC LIMIT 50",
        ) {
            Ok(s) => s,
            Err(_) => return Vec::new(),
        };
        let rows = stmt.query_map([], |r| {
            Ok(AtRiskView {
                id: r.get(0)?,
                name: r.get(1)?,
                phone: r.get(2)?,
                plan_fr: r.get(3)?,
                plan_en: r.get(4)?,
                end_date: r.get(5)?,
                last_seen: r.get(6)?,
            })
        });
        match rows {
            Ok(rows) => rows.filter_map(|r| r.ok()).collect(),
            Err(_) => Vec::new(),
        }
    }

    // -- member progress: body weight + workout logs (wger-steal) ------------------
    pub fn list_body_logs(&self, member_id: &str) -> Vec<BodyLogView> {
        let mut stmt = match self.conn.prepare(
            "SELECT log_date, weight_kg, note FROM body_logs WHERE member_id=?1 AND deleted_at IS NULL ORDER BY log_date DESC, created_at DESC LIMIT 8",
        ) {
            Ok(s) => s,
            Err(_) => return Vec::new(),
        };
        let rows = stmt.query_map(params![member_id], |r| {
            Ok(BodyLogView { log_date: r.get(0)?, weight_kg: r.get(1)?, note: r.get(2)? })
        });
        match rows {
            Ok(rows) => rows.filter_map(|r| r.ok()).collect(),
            Err(_) => Vec::new(),
        }
    }

    pub fn add_body_log(&self, member_id: &str, weight_kg: f64, note: &str, actor: &str) -> Res<String> {
        if !(weight_kg > 0.0 && weight_kg <= 500.0) {
            return Err("invalid weight".into());
        }
        let id = uid();
        let d = today().format("%Y-%m-%d").to_string();
        self.conn
            .execute(
                "INSERT INTO body_logs(id,member_id,log_date,weight_kg,note,created_at,updated_at) VALUES(?1,?2,?3,?4,?5,?6,?6)",
                params![id, member_id, d, weight_kg, note, now_iso()],
            )
            .map_err(|e| e.to_string())?;
        let payload = json!({
            "id": id, "member_id": member_id, "log_date": d, "weight_kg": weight_kg,
            "note": note, "created_at": now_iso(), "updated_at": now_iso(), "deleted_at": null
        });
        self.outbox("body_logs", &id, &payload)?;
        self.audit(actor, "member.body_log", "body_logs", &id, &json!({"member_id": member_id}))?;
        Ok(id)
    }

    pub fn list_workout_logs(&self, member_id: &str) -> Vec<WorkoutLogView> {
        let mut stmt = match self.conn.prepare(
            "SELECT log_date, exercise, detail FROM workout_logs WHERE member_id=?1 AND deleted_at IS NULL ORDER BY log_date DESC, created_at DESC LIMIT 8",
        ) {
            Ok(s) => s,
            Err(_) => return Vec::new(),
        };
        let rows = stmt.query_map(params![member_id], |r| {
            Ok(WorkoutLogView { log_date: r.get(0)?, exercise: r.get(1)?, detail: r.get(2)? })
        });
        match rows {
            Ok(rows) => rows.filter_map(|r| r.ok()).collect(),
            Err(_) => Vec::new(),
        }
    }

    pub fn add_workout_log(&self, member_id: &str, exercise: &str, detail: &str, actor: &str) -> Res<String> {
        if exercise.trim().is_empty() {
            return Err("exercise required".into());
        }
        let id = uid();
        let d = today().format("%Y-%m-%d").to_string();
        self.conn
            .execute(
                "INSERT INTO workout_logs(id,member_id,log_date,exercise,detail,created_at,updated_at) VALUES(?1,?2,?3,?4,?5,?6,?6)",
                params![id, member_id, d, exercise.trim(), detail, now_iso()],
            )
            .map_err(|e| e.to_string())?;
        let payload = json!({
            "id": id, "member_id": member_id, "log_date": d, "exercise": exercise.trim(),
            "detail": detail, "created_at": now_iso(), "updated_at": now_iso(), "deleted_at": null
        });
        self.outbox("workout_logs", &id, &payload)?;
        self.audit(actor, "member.workout_log", "workout_logs", &id, &json!({"member_id": member_id}))?;
        Ok(id)
    }

    // -- subscriptions ------------------------------------------------------------
    pub fn create_subscription(&self, member_id: &str, plan_id: &str, actor: &str) -> Res<String> {
        let plan = self
            .list_plans()
            .into_iter()
            .find(|p| p.id == plan_id)
            .ok_or_else(|| "plan not found".to_string())?;
        let start = today();
        let end = start + Duration::days(plan.duration_days - 1);
        let id = uid();
        self.conn
            .execute(
                "INSERT INTO subscriptions(id,member_id,plan_id,price_snapshot,start_date,end_date,status,created_at,updated_at) VALUES(?1,?2,?3,?4,?5,?6,'active',?7,?7)",
                params![id, member_id, plan_id, plan.price, start.format("%Y-%m-%d").to_string(), end.format("%Y-%m-%d").to_string(), now_iso()],
            )
            .map_err(|e| e.to_string())?;
        let payload = json!({
            "id": id, "member_id": member_id, "plan_id": plan_id, "price_snapshot": plan.price,
            "start_date": start.format("%Y-%m-%d").to_string(), "end_date": end.format("%Y-%m-%d").to_string(),
            "status": "active", "frozen_from": null, "frozen_days": 0, "notes": "",
            "created_at": now_iso(), "updated_at": now_iso(), "deleted_at": null
        });
        self.outbox("subscriptions", &id, &payload)?;
        self.audit(actor, "subscription.create", "subscriptions", &id, &json!({"member_id": member_id, "plan_id": plan_id}))?;
        Ok(id)
    }

    pub fn list_subscriptions(&self) -> Vec<SubView> {
        let mut stmt = match self.conn.prepare(
            "SELECT s.id, s.member_id, COALESCE(m.full_name,''), COALESCE(p.name_fr,''), COALESCE(p.name_en,''),
                    s.end_date, s.status
             FROM subscriptions s
             LEFT JOIN members m ON m.id=s.member_id
             LEFT JOIN plans p ON p.id=s.plan_id
             WHERE s.deleted_at IS NULL ORDER BY s.end_date ASC LIMIT 2000",
        ) {
            Ok(s) => s,
            Err(_) => return Vec::new(),
        };
        let rows = stmt.query_map([], |r| {
            let end: String = r.get(5)?;
            Ok(SubView {
                id: r.get(0)?,
                member_id: r.get(1)?,
                member_name: r.get(2)?,
                plan_fr: r.get(3)?,
                plan_en: r.get(4)?,
                end_date: end.clone(),
                status: r.get(6)?,
                days_remaining: days_left(&end),
            })
        });
        match rows {
            Ok(rows) => rows.filter_map(|r| r.ok()).collect(),
            Err(_) => Vec::new(),
        }
    }

    fn sub_payload(&self, id: &str) -> Res<Value> {
        self.conn
            .query_row(
                "SELECT id,member_id,plan_id,price_snapshot,start_date,end_date,status,frozen_from,frozen_days,notes,created_at,updated_at FROM subscriptions WHERE id=?1",
                params![id],
                |r| {
                    Ok(json!({
                        "id": r.get::<_, String>(0)?, "member_id": r.get::<_, String>(1)?,
                        "plan_id": r.get::<_, Option<String>>(2)?, "price_snapshot": r.get::<_, f64>(3)?,
                        "start_date": r.get::<_, String>(4)?, "end_date": r.get::<_, String>(5)?,
                        "status": r.get::<_, String>(6)?, "frozen_from": r.get::<_, Option<String>>(7)?,
                        "frozen_days": r.get::<_, i64>(8)?, "notes": r.get::<_, String>(9)?,
                        "created_at": r.get::<_, String>(10)?, "updated_at": r.get::<_, String>(11)?,
                        "deleted_at": null
                    }))
                },
            )
            .optional()
            .map_err(|e| e.to_string())?
            .ok_or_else(|| "subscription not found".to_string())
    }

    pub fn freeze_subscription(&self, id: &str, actor: &str) -> Res<()> {
        let changed = self
            .conn
            .execute(
                "UPDATE subscriptions SET status='frozen', frozen_from=?1, updated_at=?2 WHERE id=?3 AND status='active'",
                params![today_str(), now_iso(), id],
            )
            .map_err(|e| e.to_string())?;
        if changed == 0 {
            return Err("only an active subscription can be frozen".into());
        }
        self.outbox("subscriptions", id, &self.sub_payload(id)?)?;
        self.audit(actor, "subscription.freeze", "subscriptions", id, &json!({}))?;
        Ok(())
    }

    pub fn unfreeze_subscription(&self, id: &str, actor: &str) -> Res<()> {
        let (frozen_from, end_date): (Option<String>, String) = self
            .conn
            .query_row(
                "SELECT frozen_from,end_date FROM subscriptions WHERE id=?1",
                params![id],
                |r| Ok((r.get(0)?, r.get(1)?)),
            )
            .optional()
            .map_err(|e| e.to_string())?
            .ok_or_else(|| "subscription not found".to_string())?;
        let from = frozen_from.and_then(|f| parse_date(&f)).unwrap_or(today());
        let extra = (today() - from).num_days().max(0);
        let old_end = parse_date(&end_date).unwrap_or(today());
        let new_end = old_end + Duration::days(extra);
        let status = if new_end < today() { "expired" } else { "active" };
        self.conn
            .execute(
                "UPDATE subscriptions SET status=?1, frozen_from=NULL, frozen_days=frozen_days+?2, end_date=?3, updated_at=?4 WHERE id=?5",
                params![status, extra, new_end.format("%Y-%m-%d").to_string(), now_iso(), id],
            )
            .map_err(|e| e.to_string())?;
        self.outbox("subscriptions", id, &self.sub_payload(id)?)?;
        self.audit(actor, "subscription.unfreeze", "subscriptions", id, &json!({"extra_days": extra}))?;
        Ok(())
    }

    pub fn renew_subscription(&self, id: &str, actor: &str) -> Res<String> {
        let (member_id, plan_id): (String, Option<String>) = self
            .conn
            .query_row("SELECT member_id,plan_id FROM subscriptions WHERE id=?1", params![id], |r| {
                Ok((r.get(0)?, r.get(1)?))
            })
            .optional()
            .map_err(|e| e.to_string())?
            .ok_or_else(|| "subscription not found".to_string())?;
        let plan_id = plan_id.ok_or_else(|| "subscription has no plan".to_string())?;
        self.create_subscription(&member_id, &plan_id, actor)
    }

    // -- payments -----------------------------------------------------------------
    pub fn record_payment(&self, member_id: &str, amount: f64, method: &str, actor: &str) -> Res<String> {
        if amount <= 0.0 {
            return Err("amount must be > 0".into());
        }
        let sub_id: Option<String> = self
            .conn
            .query_row(
                "SELECT id FROM subscriptions WHERE member_id=?1 AND deleted_at IS NULL AND status<>'cancelled' ORDER BY end_date DESC LIMIT 1",
                params![member_id],
                |r| r.get(0),
            )
            .optional()
            .map_err(|e| e.to_string())?;
        let count: i64 = self
            .conn
            .query_row("SELECT COUNT(*) FROM payments", [], |r| r.get(0))
            .unwrap_or(0);
        let receipt = format!("R{:06}", count + 1);
        let id = uid();
        let method = if ["cash", "card", "transfer", "other"].contains(&method) { method } else { "cash" };
        let member_branch: String = self
            .conn
            .query_row(
                "SELECT COALESCE(branch_id,'') FROM members WHERE id=?1",
                params![member_id],
                |r| r.get(0),
            )
            .optional()
            .map_err(|e| e.to_string())?
            .unwrap_or_default();
        let branch = if member_branch.is_empty() {
            self.active_branch_id()
        } else {
            member_branch
        };
        self.conn
            .execute(
                "INSERT INTO payments(id,subscription_id,member_id,amount,method,branch_id,paid_at,receipt_no,recorded_by_email,created_at,updated_at) VALUES(?1,?2,?3,?4,?5,?6,?7,?8,?9,?7,?7)",
                params![id, sub_id, member_id, amount, method, branch, now_iso(), receipt, actor],
            )
            .map_err(|e| e.to_string())?;
        let payload = json!({
            "id": id, "subscription_id": sub_id, "member_id": member_id, "amount": amount, "method": method,
            "paid_at": now_iso(), "receipt_no": receipt, "recorded_by_email": actor, "note": "", "branch_id": branch,
            "created_at": now_iso(), "updated_at": now_iso(), "deleted_at": null
        });
        self.outbox("payments", &id, &payload)?;
        self.audit(actor, "payment.create", "payments", &id, &json!({"amount": amount, "receipt": receipt}))?;
        Ok(receipt)
    }

    pub fn list_payments(&self) -> Vec<PaymentView> {
        let mut stmt = match self.conn.prepare(
            "SELECT p.id,p.paid_at,COALESCE(m.full_name,''),p.amount,p.method,COALESCE(p.receipt_no,'')
             FROM payments p LEFT JOIN members m ON m.id=p.member_id
             WHERE p.deleted_at IS NULL ORDER BY p.paid_at DESC LIMIT 200",
        ) {
            Ok(s) => s,
            Err(_) => return Vec::new(),
        };
        let rows = stmt.query_map([], |r| {
            let paid_at: String = r.get(1)?;
            Ok(PaymentView {
                id: r.get(0)?,
                date: paid_at.get(..10).unwrap_or("").to_string(),
                member_name: r.get(2)?,
                amount: r.get(3)?,
                method: r.get(4)?,
                receipt_no: r.get(5)?,
            })
        });
        match rows {
            Ok(rows) => rows.filter_map(|r| r.ok()).collect(),
            Err(_) => Vec::new(),
        }
    }

    // -- attendance ---------------------------------------------------------------
    pub fn checkin(&self, identifier: &str, actor: &str) -> Res<String> {
        let v = identifier.trim();
        if v.is_empty() {
            return Err("empty code".into());
        }
        let found: Option<(String, String)> = self
            .conn
            .query_row(
                "SELECT id,full_name FROM members WHERE deleted_at IS NULL AND (upper(COALESCE(member_code,''))=upper(?1) OR replace(COALESCE(phone,''),' ','')=replace(?1,' ','')) LIMIT 1",
                params![v],
                |r| Ok((r.get(0)?, r.get(1)?)),
            )
            .optional()
            .map_err(|e| e.to_string())?;
        let (member_id, name) = found.ok_or_else(|| "member not found".to_string())?;
        // Access control lite: anti-passback cooldown between two check-ins.
        let cooldown = self.get_settings().checkin_cooldown_minutes;
        if cooldown > 0 {
            let last: Option<String> = self
                .conn
                .query_row(
                    "SELECT MAX(checked_at) FROM attendance WHERE member_id=?1 AND deleted_at IS NULL",
                    params![member_id],
                    |r| r.get(0),
                )
                .unwrap_or(None);
            if let Some(ts) = last {
                if let Ok(t) = NaiveDateTime::parse_from_str(&ts, "%Y-%m-%dT%H:%M:%SZ") {
                    let mins = (Utc::now().naive_utc() - t).num_minutes();
                    if mins >= 0 && mins < cooldown {
                        return Err("COOLDOWN".into());
                    }
                }
            }
        }
        if let Some((remaining, _total)) = self.sessions_remaining(&member_id) {
            if remaining <= 0 {
                return Err("SESSIONS_EXHAUSTED".into());
            }
        }
        let id = uid();
        self.conn
            .execute(
                "INSERT INTO attendance(id,member_id,checked_at,method,recorded_by_email,created_at,updated_at) VALUES(?1,?2,?3,'code',?4,?3,?3)",
                params![id, member_id, now_iso(), actor],
            )
            .map_err(|e| e.to_string())?;
        let payload = json!({
            "id": id, "member_id": member_id, "checked_at": now_iso(), "method": "code",
            "recorded_by_email": actor, "created_at": now_iso(), "updated_at": now_iso(), "deleted_at": null
        });
        self.outbox("attendance", &id, &payload)?;
        Ok(name)
    }

    pub fn today_attendance(&self) -> Vec<AttendanceView> {
        let mut stmt = match self.conn.prepare(
            "SELECT COALESCE(m.full_name,''), a.checked_at, a.method
             FROM attendance a LEFT JOIN members m ON m.id=a.member_id
             WHERE a.deleted_at IS NULL AND date(a.checked_at)=date('now','localtime')
             ORDER BY a.checked_at DESC LIMIT 200",
        ) {
            Ok(s) => s,
            Err(_) => return Vec::new(),
        };
        let rows = stmt.query_map([], |r| {
            let ts: String = r.get(1)?;
            Ok(AttendanceView {
                member_name: r.get(0)?,
                time: ts.get(11..16).unwrap_or("").to_string(),
                method: r.get(2)?,
            })
        });
        match rows {
            Ok(rows) => rows.filter_map(|r| r.ok()).collect(),
            Err(_) => Vec::new(),
        }
    }

    // -- branches (multi-site chains) ---------------------------------------------------
    pub fn list_branches(&self) -> Vec<BranchView> {
        let active = self.meta_get("active_branch").unwrap_or_default();
        let mut stmt = match self.conn.prepare(
            "SELECT id,name,city,is_main FROM branches WHERE deleted_at IS NULL ORDER BY is_main DESC, name",
        ) {
            Ok(s) => s,
            Err(_) => return Vec::new(),
        };
        let rows = stmt.query_map([], |r| {
            Ok(BranchView {
                id: r.get(0)?,
                name: r.get(1)?,
                city: r.get(2)?,
                is_main: r.get::<_, i64>(3).unwrap_or(0) != 0,
                active: false,
            })
        });
        match rows {
            Ok(rows) => rows
                .filter_map(|r| r.ok())
                .map(|mut b| {
                    b.active = b.id == active;
                    b
                })
                .collect(),
            Err(_) => Vec::new(),
        }
    }

    fn branch_payload(&self, id: &str) -> Res<Value> {
        self.conn.query_row(
            "SELECT id,name,city,address,phone,is_main,created_at,updated_at FROM branches WHERE id=?1",
            params![id],
            |r| {
                Ok(json!({
                    "id": r.get::<_, String>(0)?, "name": r.get::<_, String>(1)?, "city": r.get::<_, String>(2)?,
                    "address": r.get::<_, String>(3)?, "phone": r.get::<_, String>(4)?,
                    "is_main": r.get::<_, i64>(5).unwrap_or(0) != 0,
                    "created_at": r.get::<_, String>(6)?, "updated_at": r.get::<_, String>(7)?, "deleted_at": null
                }))
            },
        ).map_err(|e| e.to_string())
    }

    pub fn add_branch(&self, name: &str, city: &str, actor: &str) -> Res<String> {
        let name = name.trim();
        if name.is_empty() {
            return Err("name required".into());
        }
        let id = uid();
        let count: i64 = self
            .conn
            .query_row("SELECT COUNT(*) FROM branches WHERE deleted_at IS NULL", [], |r| r.get(0))
            .unwrap_or(0);
        let is_main: i64 = if count == 0 { 1 } else { 0 };
        self.conn.execute(
            "INSERT INTO branches(id,name,city,is_main,created_at,updated_at) VALUES(?1,?2,?3,?4,?5,?5)",
            params![id, name, city.trim(), is_main, now_iso()],
        ).map_err(|e| e.to_string())?;
        if is_main == 1 {
            let _ = self.meta_set("active_branch", &id);
        }
        self.outbox("branches", &id, &self.branch_payload(&id)?)?;
        self.audit(actor, "branch.create", "branches", &id, &json!({"name": name}))?;
        Ok(id)
    }

    pub fn set_main_branch(&self, id: &str, actor: &str) -> Res<()> {
        let prev: Vec<String> = {
            let mut stmt = self.conn.prepare("SELECT id FROM branches WHERE is_main=1 AND deleted_at IS NULL").map_err(|e| e.to_string())?;
            let rows = stmt.query_map([], |r| r.get::<_, String>(0)).map_err(|e| e.to_string())?;
            rows.filter_map(|r| r.ok()).collect()
        };
        self.conn.execute("UPDATE branches SET is_main=0, updated_at=?1 WHERE is_main=1", params![now_iso()]).map_err(|e| e.to_string())?;
        self.conn.execute("UPDATE branches SET is_main=1, updated_at=?1 WHERE id=?2", params![now_iso(), id]).map_err(|e| e.to_string())?;
        for pid in &prev {
            if pid != id {
                let _ = self.outbox("branches", pid, &self.branch_payload(pid)?);
            }
        }
        self.outbox("branches", id, &self.branch_payload(id)?)?;
        self.audit(actor, "branch.set_main", "branches", id, &json!({}))?;
        Ok(())
    }

    pub fn set_active_branch(&self, id: &str) {
        let _ = self.meta_set("active_branch", id);
    }

    /// The branch this PC works for: explicit meta choice, else the main branch.
    pub fn active_branch_id(&self) -> String {
        if let Some(a) = self.meta_get("active_branch") {
            if !a.is_empty() {
                let ok: i64 = self.conn.query_row(
                    "SELECT COUNT(*) FROM branches WHERE id=?1 AND deleted_at IS NULL",
                    params![a],
                    |r| r.get(0),
                ).unwrap_or(0);
                if ok > 0 {
                    return a;
                }
            }
        }
        self.conn.query_row(
            "SELECT id FROM branches WHERE is_main=1 AND deleted_at IS NULL LIMIT 1",
            [],
            |r| r.get::<_, String>(0),
        ).optional().ok().flatten().unwrap_or_default()
    }

    pub fn revenue_by_branch(&self) -> Vec<(String, f64)> {
        let mut stmt = match self.conn.prepare(
            "SELECT COALESCE(b.name,''), COALESCE(SUM(p.amount),0) FROM payments p LEFT JOIN branches b ON b.id=p.branch_id WHERE p.deleted_at IS NULL GROUP BY COALESCE(p.branch_id,'') ORDER BY 2 DESC LIMIT 10",
        ) {
            Ok(s) => s,
            Err(_) => return Vec::new(),
        };
        let rows = stmt.query_map([], |r| Ok((r.get::<_, String>(0)?, r.get::<_, f64>(1)?)));
        match rows {
            Ok(rows) => rows.filter_map(|r| r.ok()).collect(),
            Err(_) => Vec::new(),
        }
    }

    // -- trainers & classes ---------------------------------------------------------
    pub fn list_trainers(&self) -> Vec<TrainerView> {
        let mut stmt = match self.conn.prepare(
            "SELECT id,full_name,specialties_fr,specialties_en FROM trainers WHERE deleted_at IS NULL AND is_active=1 ORDER BY sort_order, full_name",
        ) {
            Ok(s) => s,
            Err(_) => return Vec::new(),
        };
        let rows = stmt.query_map([], |r| {
            Ok(TrainerView {
                id: r.get(0)?,
                full_name: r.get(1)?,
                specialty_fr: r.get(2)?,
                specialty_en: r.get(3)?,
            })
        });
        match rows {
            Ok(rows) => rows.filter_map(|r| r.ok()).collect(),
            Err(_) => Vec::new(),
        }
    }

    pub fn add_trainer(&self, name: &str, spec_fr: &str, spec_en: &str, actor: &str) -> Res<String> {
        if name.trim().is_empty() {
            return Err("name required".into());
        }
        let id = uid();
        self.conn
            .execute(
                "INSERT INTO trainers(id,full_name,specialties_fr,specialties_en,created_at,updated_at) VALUES(?1,?2,?3,?4,?5,?5)",
                params![id, name.trim(), spec_fr, spec_en, now_iso()],
            )
            .map_err(|e| e.to_string())?;
        let payload = json!({
            "id": id, "full_name": name.trim(), "photo_url": null,
            "specialties_fr": spec_fr, "specialties_en": spec_en, "bio_fr": "", "bio_en": "",
            "is_active": true, "sort_order": 0, "created_at": now_iso(), "updated_at": now_iso(), "deleted_at": null
        });
        self.outbox("trainers", &id, &payload)?;
        self.audit(actor, "trainer.create", "trainers", &id, &json!({}))?;
        Ok(id)
    }

    pub fn list_classes(&self) -> Vec<ClassView> {
        let mut stmt = match self.conn.prepare(
            "SELECT c.id,c.title_fr,c.title_en,COALESCE(t.full_name,''),c.day_of_week,c.start_time,c.end_time
             FROM classes c LEFT JOIN trainers t ON t.id=c.trainer_id
             WHERE c.deleted_at IS NULL AND c.is_active=1 ORDER BY c.day_of_week, c.start_time",
        ) {
            Ok(s) => s,
            Err(_) => return Vec::new(),
        };
        let rows = stmt.query_map([], |r| {
            Ok(ClassView {
                id: r.get(0)?,
                title_fr: r.get(1)?,
                title_en: r.get(2)?,
                trainer_name: r.get(3)?,
                day_of_week: r.get(4)?,
                start_time: r.get(5)?,
                end_time: r.get(6)?,
            })
        });
        match rows {
            Ok(rows) => rows.filter_map(|r| r.ok()).collect(),
            Err(_) => Vec::new(),
        }
    }

    pub fn add_class(
        &self,
        title_fr: &str,
        title_en: &str,
        trainer_id: &str,
        day_of_week: i64,
        start_time: &str,
        end_time: &str,
        capacity: i64,
        actor: &str,
    ) -> Res<String> {
        let id = uid();
        let trainer: Option<String> = if trainer_id.is_empty() { None } else { Some(trainer_id.to_string()) };
        let cap: Option<i64> = if capacity > 0 { Some(capacity) } else { None };
        self.conn
            .execute(
                "INSERT INTO classes(id,trainer_id,title_fr,title_en,day_of_week,start_time,end_time,capacity,created_at,updated_at) VALUES(?1,?2,?3,?4,?5,?6,?7,?8,?9,?9)",
                params![id, trainer, title_fr, title_en, day_of_week.clamp(0, 6), start_time, end_time, cap, now_iso()],
            )
            .map_err(|e| e.to_string())?;
        let payload = json!({
            "id": id, "trainer_id": trainer, "title_fr": title_fr, "title_en": title_en,
            "day_of_week": day_of_week.clamp(0, 6), "start_time": start_time, "end_time": end_time,
            "capacity": cap, "room": "", "is_active": true,
            "created_at": now_iso(), "updated_at": now_iso(), "deleted_at": null
        });
        self.outbox("classes", &id, &payload)?;
        self.audit(actor, "class.create", "classes", &id, &json!({}))?;
        Ok(id)
    }

    // -- shop (products & sales) -----------------------------------------------------
    pub fn list_products(&self) -> Vec<ProductView> {
        let mut stmt = match self.conn.prepare(
            "SELECT id,name,price,stock FROM products WHERE deleted_at IS NULL AND is_active=1 ORDER BY name",
        ) {
            Ok(s) => s,
            Err(_) => return Vec::new(),
        };
        let rows = stmt.query_map([], |r| {
            Ok(ProductView {
                id: r.get(0)?,
                name: r.get(1)?,
                price: r.get(2)?,
                stock: r.get(3)?,
            })
        });
        match rows {
            Ok(rows) => rows.filter_map(|r| r.ok()).collect(),
            Err(_) => Vec::new(),
        }
    }

    pub fn add_product(&self, name: &str, price: f64, stock: i64, actor: &str) -> Res<String> {
        if name.trim().is_empty() {
            return Err("name required".into());
        }
        let id = uid();
        self.conn
            .execute(
                "INSERT INTO products(id,name,price,stock,created_at,updated_at) VALUES(?1,?2,?3,?4,?5,?5)",
                params![id, name.trim(), price, stock.max(0), now_iso()],
            )
            .map_err(|e| e.to_string())?;
        let payload = json!({
            "id": id, "name": name.trim(), "sku": null, "price": price, "cost_price": null,
            "stock": stock.max(0), "is_active": true,
            "created_at": now_iso(), "updated_at": now_iso(), "deleted_at": null
        });
        self.outbox("products", &id, &payload)?;
        self.audit(actor, "product.create", "products", &id, &json!({}))?;
        Ok(id)
    }

    fn product_payload(&self, id: &str) -> Value {
        self.conn
            .query_row(
                "SELECT id,name,sku,price,cost_price,stock,is_active,created_at,updated_at FROM products WHERE id=?1",
                params![id],
                |r| {
                    Ok(json!({
                        "id": r.get::<_, String>(0)?, "name": r.get::<_, String>(1)?, "sku": r.get::<_, Option<String>>(2)?,
                        "price": r.get::<_, f64>(3)?, "cost_price": r.get::<_, Option<f64>>(4)?, "stock": r.get::<_, i64>(5)?,
                        "is_active": r.get::<_, i64>(6).unwrap_or(1) != 0, "created_at": r.get::<_, String>(7)?,
                        "updated_at": r.get::<_, String>(8)?, "deleted_at": null
                    }))
                },
            )
            .optional()
            .ok()
            .flatten()
            .unwrap_or_else(|| json!({"id": id}))
    }

    /// items: (product_id, name, unit_price, quantity)
    pub fn create_sale(&self, items: &[(String, String, f64, i64)], method: &str, actor: &str) -> Res<f64> {
        if items.is_empty() {
            return Err("empty cart".into());
        }
        let total: f64 = items.iter().map(|(_, _, p, q)| p * *q as f64).sum();
        let sale_id = uid();
        let method = if ["cash", "card", "transfer", "other"].contains(&method) { method } else { "cash" };
        self.conn
            .execute(
                "INSERT INTO sales(id,total,method,sold_at,recorded_by_email,created_at,updated_at) VALUES(?1,?2,?3,?4,?5,?4,?4)",
                params![sale_id, total, method, now_iso(), actor],
            )
            .map_err(|e| e.to_string())?;
        for (pid, pname, price, qty) in items {
            let item_id = uid();
            self.conn
                .execute(
                    "INSERT INTO sale_items(id,sale_id,product_id,product_name,unit_price,quantity,line_total,created_at,updated_at) VALUES(?1,?2,?3,?4,?5,?6,?7,?8,?8)",
                    params![item_id, sale_id, pid, pname, price, qty, price * *qty as f64, now_iso()],
                )
                .map_err(|e| e.to_string())?;
            self.conn
                .execute("UPDATE products SET stock=MAX(stock-?1,0), updated_at=?2 WHERE id=?3", params![qty, now_iso(), pid])
                .map_err(|e| e.to_string())?;
            let item_payload = json!({
                "id": item_id, "sale_id": sale_id, "product_id": pid, "product_name": pname,
                "unit_price": price, "quantity": qty,
                "created_at": now_iso(), "updated_at": now_iso()
            });
            self.outbox("sale_items", &item_id, &item_payload)?;
            self.outbox("products", pid, &self.product_payload(pid))?;
        }
        let sale_payload = json!({
            "id": sale_id, "total": total, "method": method, "sold_at": now_iso(),
            "recorded_by_email": actor, "created_at": now_iso(), "updated_at": now_iso(), "deleted_at": null
        });
        self.outbox("sales", &sale_id, &sale_payload)?;
        self.audit(actor, "sale.create", "sales", &sale_id, &json!({"total": total}))?;
        Ok(total)
    }

    // -- expenses ----------------------------------------------------------------------
    pub fn list_expenses(&self) -> Vec<ExpenseView> {
        let mut stmt = match self.conn.prepare(
            "SELECT id,title,category,amount,spent_at FROM expenses WHERE deleted_at IS NULL ORDER BY spent_at DESC LIMIT 200",
        ) {
            Ok(s) => s,
            Err(_) => return Vec::new(),
        };
        let rows = stmt.query_map([], |r| {
            Ok(ExpenseView {
                id: r.get(0)?,
                title: r.get(1)?,
                category: r.get(2)?,
                amount: r.get(3)?,
                spent_at: r.get(4)?,
            })
        });
        match rows {
            Ok(rows) => rows.filter_map(|r| r.ok()).collect(),
            Err(_) => Vec::new(),
        }
    }

    pub fn add_expense(&self, title: &str, category: &str, amount: f64, actor: &str) -> Res<String> {
        if title.trim().is_empty() || amount < 0.0 {
            return Err("invalid expense".into());
        }
        let id = uid();
        self.conn
            .execute(
                "INSERT INTO expenses(id,title,category,amount,spent_at,recorded_by_email,created_at,updated_at) VALUES(?1,?2,?3,?4,?5,?6,?7,?7)",
                params![id, title.trim(), category, amount, today_str(), actor, now_iso()],
            )
            .map_err(|e| e.to_string())?;
        let payload = json!({
            "id": id, "title": title.trim(), "category": category, "amount": amount,
            "spent_at": today_str(), "note": "", "recorded_by_email": actor,
            "created_at": now_iso(), "updated_at": now_iso(), "deleted_at": null
        });
        self.outbox("expenses", &id, &payload)?;
        self.audit(actor, "expense.create", "expenses", &id, &json!({"amount": amount}))?;
        Ok(id)
    }

    // -- announcements -------------------------------------------------------------------
    pub fn list_announcements(&self) -> Vec<AnnouncementView> {
        let mut stmt = match self.conn.prepare(
            "SELECT id,title_fr,title_en,body_fr,body_en,is_published FROM announcements WHERE deleted_at IS NULL ORDER BY created_at DESC LIMIT 100",
        ) {
            Ok(s) => s,
            Err(_) => return Vec::new(),
        };
        let rows = stmt.query_map([], |r| {
            Ok(AnnouncementView {
                id: r.get(0)?,
                title_fr: r.get(1)?,
                title_en: r.get(2)?,
                body_fr: r.get(3)?,
                body_en: r.get(4)?,
                is_published: r.get::<_, i64>(5).unwrap_or(0) != 0,
            })
        });
        match rows {
            Ok(rows) => rows.filter_map(|r| r.ok()).collect(),
            Err(_) => Vec::new(),
        }
    }

    pub fn add_announcement(&self, title_fr: &str, title_en: &str, body_fr: &str, body_en: &str, publish: bool, actor: &str) -> Res<String> {
        let id = uid();
        self.conn
            .execute(
                "INSERT INTO announcements(id,title_fr,title_en,body_fr,body_en,is_published,published_at,created_at,updated_at) VALUES(?1,?2,?3,?4,?5,?6,?7,?8,?8)",
                params![id, title_fr, title_en, body_fr, body_en, if publish { 1 } else { 0 }, if publish { Some(now_iso()) } else { None }, now_iso()],
            )
            .map_err(|e| e.to_string())?;
        let payload = json!({
            "id": id, "title_fr": title_fr, "title_en": title_en, "body_fr": body_fr, "body_en": body_en,
            "is_published": publish, "published_at": if publish { now_iso() } else { Value::Null.to_string() },
            "expires_at": null, "created_at": now_iso(), "updated_at": now_iso(), "deleted_at": null
        });
        // fix published_at type when unpublished
        let payload = if publish { payload } else {
            json!({
                "id": id, "title_fr": title_fr, "title_en": title_en, "body_fr": body_fr, "body_en": body_en,
                "is_published": false, "published_at": null, "expires_at": null,
                "created_at": now_iso(), "updated_at": now_iso(), "deleted_at": null
            })
        };
        self.outbox("announcements", &id, &payload)?;
        self.audit(actor, "announcement.create", "announcements", &id, &json!({}))?;
        Ok(id)
    }

    pub fn toggle_announcement(&self, id: &str, actor: &str) -> Res<()> {
        self.conn
            .execute(
                "UPDATE announcements SET is_published=1-is_published, published_at=CASE WHEN is_published=0 THEN ?1 ELSE published_at END, updated_at=?1 WHERE id=?2",
                params![now_iso(), id],
            )
            .map_err(|e| e.to_string())?;
        let payload = self.conn.query_row(
            "SELECT id,title_fr,title_en,body_fr,body_en,is_published,published_at,expires_at,created_at,updated_at FROM announcements WHERE id=?1",
            params![id],
            |r| {
                Ok(json!({
                    "id": r.get::<_, String>(0)?, "title_fr": r.get::<_, String>(1)?, "title_en": r.get::<_, String>(2)?,
                    "body_fr": r.get::<_, String>(3)?, "body_en": r.get::<_, String>(4)?,
                    "is_published": r.get::<_, i64>(5).unwrap_or(0) != 0, "published_at": r.get::<_, Option<String>>(6)?,
                    "expires_at": r.get::<_, Option<String>>(7)?, "created_at": r.get::<_, String>(8)?,
                    "updated_at": r.get::<_, String>(9)?, "deleted_at": null
                }))
            },
        );
        if let Ok(p) = payload {
            self.outbox("announcements", id, &p)?;
        }
        self.audit(actor, "announcement.toggle", "announcements", id, &json!({}))?;
        Ok(())
    }

    // -- dashboard -------------------------------------------------------------------------
    pub fn stats(&self) -> Stats {
        let mut revenue: f64 = self
            .conn
            .query_row(
                "SELECT COALESCE(SUM(amount),0) FROM payments WHERE deleted_at IS NULL AND date(paid_at)=date('now','localtime')",
                [],
                |r| r.get(0),
            )
            .unwrap_or(0.0);
        let sales_today: f64 = self
            .conn
            .query_row(
                "SELECT COALESCE(SUM(total),0) FROM sales WHERE deleted_at IS NULL AND date(sold_at)=date('now','localtime')",
                [],
                |r| r.get(0),
            )
            .unwrap_or(0.0);
        revenue += sales_today;
        let active: i64 = self
            .conn
            .query_row(
                "SELECT COUNT(DISTINCT member_id) FROM subscriptions WHERE deleted_at IS NULL AND status IN ('active','frozen') AND end_date>=?1",
                params![today_str()],
                |r| r.get(0),
            )
            .unwrap_or(0);
        let expiring: i64 = self
            .conn
            .query_row(
                "SELECT COUNT(*) FROM subscriptions WHERE deleted_at IS NULL AND status='active' AND end_date=?1",
                params![today_str()],
                |r| r.get(0),
            )
            .unwrap_or(0);
        let checkins: i64 = self
            .conn
            .query_row(
                "SELECT COUNT(*) FROM attendance WHERE deleted_at IS NULL AND date(checked_at)=date('now','localtime')",
                [],
                |r| r.get(0),
            )
            .unwrap_or(0);
        let mut chart = [0f64; 7];
        for i in 0..7 {
            let day = today() - Duration::days((6 - i) as i64);
            let ds = day.format("%Y-%m-%d").to_string();
            let c: i64 = self
                .conn
                .query_row(
                    "SELECT COUNT(*) FROM attendance WHERE deleted_at IS NULL AND date(checked_at)=?1",
                    params![ds],
                    |r| r.get(0),
                )
                .unwrap_or(0);
            chart[i] = c as f64;
        }
        let _ = today().year();
        Stats {
            revenue_today: revenue,
            sales_today,
            active_members: active,
            expiring_today: expiring,
            checkins_today: checkins,
            chart,
        }
    }

    pub fn expiring_soon(&self) -> Vec<MemberView> {
        let until = (today() + Duration::days(7)).format("%Y-%m-%d").to_string();
        let mut stmt = match self.conn.prepare(
            "SELECT DISTINCT m.id FROM members m JOIN subscriptions s ON s.member_id=m.id
             WHERE m.deleted_at IS NULL AND s.deleted_at IS NULL AND s.status='active'
               AND s.end_date>=?1 AND s.end_date<=?2 ORDER BY s.end_date LIMIT 20",
        ) {
            Ok(s) => s,
            Err(_) => return Vec::new(),
        };
        let ids: Vec<String> = match stmt.query_map(params![today_str(), until], |r| r.get::<_, String>(0)) {
            Ok(rows) => rows.filter_map(|r| r.ok()).collect(),
            Err(_) => Vec::new(),
        };
        ids.iter().filter_map(|id| self.member_view_by_id(id).ok()).collect()
    }

    pub fn payment_by_receipt(&self, receipt_no: &str) -> Res<PaymentView> {
        self.conn
            .query_row(
                "SELECT p.id,p.paid_at,COALESCE(m.full_name,''),p.amount,p.method,COALESCE(p.receipt_no,'')
                 FROM payments p LEFT JOIN members m ON m.id=p.member_id
                 WHERE p.receipt_no=?1 AND p.deleted_at IS NULL",
                params![receipt_no],
                |r| {
                    let paid_at: String = r.get(1)?;
                    Ok(PaymentView {
                        id: r.get(0)?,
                        date: paid_at.get(..10).unwrap_or("").to_string(),
                        member_name: r.get(2)?,
                        amount: r.get(3)?,
                        method: r.get(4)?,
                        receipt_no: r.get(5)?,
                    })
                },
            )
            .optional()
            .map_err(|e| e.to_string())?
            .ok_or_else(|| "receipt not found".to_string())
    }

    /// Load a small demo dataset (plans, members, subscriptions, payments,
    /// check-ins, a coach, a class, products and one expense). Only runs on
    /// an empty database so real data can never be polluted accidentally.
    pub fn seed_demo(&self, actor: &str) -> Res<String> {
        if !self.list_plans().is_empty() || !self.list_members("").is_empty() {
            return Err("database not empty".into());
        }
        let p1 = self.add_plan("Mensuel", "Monthly", 3000.0, 30, "", actor)?;
        let p2 = self.add_plan("Trimestriel", "Quarterly", 7500.0, 90, "", actor)?;
        let _p3 = self.add_plan("Annuel", "Yearly", 24000.0, 365, "", actor)?;

        let m1 = self.add_member("Karim Benali", "0550000000", "karim@mail.com", actor)?;
        let m2 = self.add_member("Sara Mansouri", "0661000000", "sara@mail.com", actor)?;
        let _m3 = self.add_member("Yacine Cherif", "0772000000", "yacine@mail.com", actor)?;

        self.create_subscription(&m1.id, &p2, actor)?;
        self.record_payment(&m1.id, 7500.0, "cash", actor)?;
        self.create_subscription(&m2.id, &p1, actor)?;
        self.record_payment(&m2.id, 3000.0, "cash", actor)?;

        self.checkin(&m1.member_code, actor)?;
        self.checkin(&m2.phone, actor)?;

        let t1 = self.add_trainer("Sara Mansouri", "Musculation, perte de poids", "Strength, weight loss", actor)?;
        let _ = self.add_class("Cardio du matin", "Morning cardio", &t1, 0, "07:00", "08:00", 20, actor);
        let _ = self.add_product("Proteine whey 1kg", 4500.0, 24, actor);
        let _ = self.add_product("Eau minerale 1L", 100.0, 120, actor);
        let _ = self.add_expense("Electricite", "utilities", 8500.0, actor);

        Ok("seeded".to_string())
    }
}

fn null_if_empty(s: &str) -> Option<String> {
    let t = s.trim();
    if t.is_empty() {
        None
    } else {
        Some(t.to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn test_db() -> Db {
        let conn = Connection::open_in_memory().unwrap();
        conn.execute_batch(SCHEMA).unwrap();
        migrate(&conn);
        Db { conn }
    }

    #[test]
    fn member_payment_and_revenue() {
        let db = test_db();
        let m = db.add_member("Test Member", "0550000000", "", "owner@test").unwrap();
        assert!(m.member_code.starts_with("GF"), "code: {}", m.member_code);
        db.record_payment(&m.id, 1000.0, "cash", "owner@test").unwrap();
        let s = db.stats();
        assert_eq!(s.revenue_today, 1000.0);
        assert_eq!(s.active_members, 0);
    }

    #[test]
    fn sessions_gate_blocks_checkin() {
        let db = test_db();
        let m = db.add_member("Session Member", "0551111111", "", "owner@test").unwrap();
        let plan = db.add_plan("Pack 1 Seance", "Pack 1 Session", 5000.0, 30, "", "owner@test").unwrap();
        db.conn
            .execute("UPDATE plans SET sessions_count=1 WHERE id=?1", params![plan])
            .unwrap();
        db.create_subscription(&m.id, &plan, "owner@test").unwrap();
        assert!(db.checkin("0551111111", "owner@test").is_ok());
        let err = db.checkin("0551111111", "owner@test").unwrap_err();
        assert!(err.contains("SESSIONS_EXHAUSTED"), "got: {err}");
    }

    #[test]
    fn branches_main_and_member_tag() {
        let db = test_db();
        let b1 = db.add_branch("Centre", "Alger", "o@t").unwrap();
        let b2 = db.add_branch("Ouest", "Oran", "o@t").unwrap();
        assert_eq!(db.list_branches().len(), 2);
        assert!(db.list_branches().iter().find(|b| b.id == b1).unwrap().is_main);
        db.set_main_branch(&b2, "o@t").unwrap();
        assert!(db.list_branches().iter().find(|b| b.id == b2).unwrap().is_main);
        db.set_active_branch(&b2);
        let m = db.add_member("Branch Member", "0552222222", "", "o@t").unwrap();
        let br: String = db.conn.query_row("SELECT branch_id FROM members WHERE id=?1", params![m.id], |r| r.get(0)).unwrap();
        assert_eq!(br, b2);
        assert_eq!(db.active_branch_id(), b2);
    }

    #[test]
    fn validate_backup_rejects_non_database() {
        let path = std::env::temp_dir().join(format!("gymflow_test_{}.txt", std::process::id()));
        std::fs::write(&path, b"this is not a sqlite database").unwrap();
        assert!(Db::validate_backup(&path).is_err());
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn validate_backup_accepts_real_database() {
        let path = std::env::temp_dir().join(format!("gymflow_test_ok_{}.db", std::process::id()));
        {
            let conn = Connection::open(&path).unwrap();
            conn.execute_batch(SCHEMA).unwrap();
        }
        assert!(Db::validate_backup(&path).is_ok());
        let _ = std::fs::remove_file(&path);
    }
}
