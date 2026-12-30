//! Thin Tauri command layer: lock → validate session → repo/SQL → map errors.

use crate::cloud;
use crate::db::{self, now};
use crate::models::*;
use crate::repo;
use crate::security;
use rusqlite::{params, Connection, OptionalExtension};
use serde_json::Value;
use std::path::PathBuf;
use std::sync::{Mutex, MutexGuard};
use tauri::State;

pub struct AppState {
    pub conn: Mutex<Connection>,
    pub session: Mutex<Option<Session>>,
    pub data_dir: PathBuf,
}

impl AppState {
    pub fn db(&self) -> Result<MutexGuard<'_, Connection>, String> {
        self.conn.lock().map_err(|_| "قاعدة البيانات مشغولة، أعد المحاولة".to_string())
    }

    pub fn session(&self) -> Result<Session, String> {
        let guard = self.session.lock().map_err(|_| "خطأ في الجلسة".to_string())?;
        guard.clone().ok_or_else(|| "الجلسة منتهية — سجّل الدخول من جديد".to_string())
    }
}

fn gym_id_of(state: &AppState) -> Result<String, String> {
    Ok(state.session()?.gym_id)
}

fn bootstrap_inner(conn: &Connection, session: Option<Session>) -> Bootstrap {
    let first_run = conn
        .query_row("select count(*) from users", [], |r| r.get::<_, i64>(0))
        .unwrap_or(0)
        == 0;
    Bootstrap {
        first_run,
        session,
        gym: repo::load_gym(conn),
    }
}

/* ─────────────────────────────────────────────────────────────────── auth ── */

#[tauri::command]
pub fn bootstrap(state: State<'_, AppState>) -> Result<Bootstrap, String> {
    let conn = state.db()?;
    let session = state.session.lock().ok().and_then(|s| s.clone());
    Ok(bootstrap_inner(&conn, session))
}

#[tauri::command]
pub fn register_owner(state: State<'_, AppState>, input: RegisterInput) -> Result<Bootstrap, String> {
    let conn = state.db()?;

    let users: i64 = conn
        .query_row("select count(*) from users", [], |r| r.get(0))
        .unwrap_or(0);
    if users > 0 {
        return Err("يوجد حساب مالك على هذا الجهاز — استخدم تسجيل الدخول".into());
    }

    let email = security::normalize_email(&input.email);
    if !email.contains('@') {
        return Err("بريد إلكتروني غير صالح".into());
    }
    security::validate_password(&input.password)?;

    let hash = security::hash_password(&input.password)?;
    let user_id = db::uid();
    let ts = now();
    conn.execute(
        "insert into users (id, email, full_name, password_hash, role, created_at)
         values (?1, ?2, ?3, ?4, 'owner', ?5)",
        params![user_id, email, input.full_name.trim(), hash, ts],
    )
    .map_err(|e| format!("تعذّر إنشاء الحساب: {e}"))?;

    let slug = security::slugify(&input.gym_name);
    let gym_id = repo::create_gym(&conn, &user_id, input.gym_name.trim(), &slug, input.city.as_deref())
        .map_err(|e| format!("تعذّر إنشاء النادي: {e}"))?;
    repo::seed_plans(&conn, &gym_id).map_err(|e| format!("تعذّر تهيئة العروض: {e}"))?;
    conn.execute(
        "insert into staff (id, gym_id, full_name, email, role, active, created_at, updated_at, dirty)
         values (?1, ?2, ?3, ?4, 'owner', 1, ?5, ?5, 1)",
        params![db::uid(), gym_id, input.full_name.trim(), email, ts],
    )
    .ok();

    let session = Session {
        user_id,
        email: email.clone(),
        full_name: input.full_name.trim().to_string(),
        role: "owner".into(),
        gym_id,
    };
    if let Ok(mut guard) = state.session.lock() {
        *guard = Some(session.clone());
    }

    Ok(bootstrap_inner(&conn, Some(session)))
}

#[tauri::command]
pub fn login(state: State<'_, AppState>, input: LoginInput) -> Result<Bootstrap, String> {
    let conn = state.db()?;
    let email = security::normalize_email(&input.email);

    let row: Option<(String, String, String, String, String)> = conn
        .query_row(
            "select id, email, full_name, password_hash, role from users where email = ?1",
            [&email],
            |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?, r.get(4)?)),
        )
        .optional()
        .map_err(|e| e.to_string())?;

    let Some((user_id, user_email, full_name, hash, role)) = row else {
        return Err("البريد الإلكتروني أو كلمة المرور غير صحيحة".into());
    };
    if !security::verify_password(&input.password, &hash) {
        return Err("البريد الإلكتروني أو كلمة المرور غير صحيحة".into());
    }

    let gym = repo::load_gym(&conn).ok_or("لا توجد بيانات نادٍ محلية")?;
    let session = Session { user_id, email: user_email, full_name, role, gym_id: gym.id };
    if let Ok(mut guard) = state.session.lock() {
        *guard = Some(session.clone());
    }
    Ok(bootstrap_inner(&conn, Some(session)))
}

#[tauri::command]
pub fn logout(state: State<'_, AppState>) -> Result<(), String> {
    if let Ok(mut guard) = state.session.lock() {
        *guard = None;
    }
    Ok(())
}

#[tauri::command]
pub fn reset_all(state: State<'_, AppState>, password: String) -> Result<(), String> {
    // Requires the owner password as a guard against accidental wipes.
    let conn = state.db()?;
    let hash: Option<String> = conn
        .query_row("select password_hash from users limit 1", [], |r| r.get(0))
        .optional()
        .map_err(|e| e.to_string())?;
    if let Some(h) = hash {
        if !security::verify_password(&password, &h) {
            return Err("كلمة المرور غير صحيحة".into());
        }
    }
    for table in [
        "checkins", "payments", "subscriptions", "expenses", "announcements", "staff",
        "members", "plans", "gyms", "users",
    ] {
        conn.execute(&format!("delete from {table}"), []).ok();
    }
    for key in ["cloud_url", "cloud_anon", "cloud_ref", "cloud_email", "cloud_access",
                "cloud_refresh", "cloud_user_id", "cloud_state", "cloud_last_sync",
                "cloud_last_pull", "cloud_last_error"] {
        db::del_setting(&conn, key);
    }
    if let Ok(mut guard) = state.session.lock() {
        *guard = None;
    }
    Ok(())
}

/* ─────────────────────────────────────────────────────────────── gym/theme ── */

#[tauri::command]
pub fn update_gym(state: State<'_, AppState>, patch: Value) -> Result<Gym, String> {
    let conn = state.db()?;
    state.session()?;
    repo::update_gym(&conn, &patch)
}

#[tauri::command]
pub fn set_open(state: State<'_, AppState>, open: bool, mode: Option<String>) -> Result<Gym, String> {
    let conn = state.db()?;
    state.session()?;
    let status_mode: String = mode.unwrap_or_else(|| "manual".to_string());
    repo::update_gym(
        &conn,
        &serde_json::json!({
            "isOpen": open,
            "statusMode": status_mode,
        }),
    )
}

#[tauri::command]
pub fn change_theme(state: State<'_, AppState>, theme: Theme) -> Result<Gym, String> {
    let conn = state.db()?;
    state.session()?;
    let value = serde_json::to_value(&theme).map_err(|e| e.to_string())?;
    repo::update_gym(&conn, &serde_json::json!({ "theme": value }))
}

/* ──────────────────────────────────────────────────────────────── members ── */

#[tauri::command]
pub fn list_members(state: State<'_, AppState>, q: Option<String>) -> Result<Vec<Member>, String> {
    let conn = state.db()?;
    let gym_id = gym_id_of(&state)?;
    repo::list_members(&conn, &gym_id, &q.unwrap_or_default()).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn save_member(state: State<'_, AppState>, input: MemberInput) -> Result<Member, String> {
    let conn = state.db()?;
    let gym_id = gym_id_of(&state)?;
    repo::save_member(&conn, &gym_id, &input)
}

#[tauri::command]
pub fn delete_member(state: State<'_, AppState>, id: String) -> Result<(), String> {
    let conn = state.db()?;
    state.session()?;
    repo::delete_member(&conn, &id).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn member_profile(state: State<'_, AppState>, id: String) -> Result<MemberProfile, String> {
    let conn = state.db()?;
    let gym_id = gym_id_of(&state)?;
    let member = repo::get_member(&conn, &id).ok_or("العضو غير موجود")?;
    let history = {
        let all = repo::list_subscriptions(&conn, &gym_id, None).map_err(|e| e.to_string())?;
        all.into_iter().filter(|s| s.member_id == id).collect::<Vec<_>>()
    };
    let payments = repo::list_payments(&conn, &gym_id, None, None)
        .map_err(|e| e.to_string())?
        .into_iter()
        .filter(|p| p.member_id.as_deref() == Some(id.as_str()))
        .collect::<Vec<_>>();
    let checkins = repo::member_checkins(&conn, &id, 20).map_err(|e| e.to_string())?;

    Ok(MemberProfile {
        subscription: history.first().cloned(),
        member,
        history,
        payments,
        checkins,
    })
}

/* ────────────────────────────────────────────────────────────────── plans ── */

#[tauri::command]
pub fn list_plans(state: State<'_, AppState>) -> Result<Vec<Plan>, String> {
    let conn = state.db()?;
    let gym_id = gym_id_of(&state)?;
    repo::list_plans(&conn, &gym_id).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn save_plan(state: State<'_, AppState>, input: PlanInput) -> Result<Plan, String> {
    let conn = state.db()?;
    let gym_id = gym_id_of(&state)?;
    repo::save_plan(&conn, &gym_id, &input)
}

#[tauri::command]
pub fn delete_plan(state: State<'_, AppState>, id: String) -> Result<(), String> {
    let conn = state.db()?;
    state.session()?;
    repo::delete_plan(&conn, &id).map_err(|e| e.to_string())
}

/* ─────────────────────────────────────────────────────────── subscriptions ── */

#[tauri::command]
pub fn list_subscriptions(state: State<'_, AppState>, status: Option<String>) -> Result<Vec<Subscription>, String> {
    let conn = state.db()?;
    let gym_id = gym_id_of(&state)?;
    repo::list_subscriptions(&conn, &gym_id, status.as_deref()).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn create_subscription(state: State<'_, AppState>, input: NewSubscriptionInput) -> Result<Subscription, String> {
    let conn = state.db()?;
    let session = state.session()?;
    repo::create_subscription(&conn, &session.gym_id, &input, &session.full_name)
}

#[tauri::command]
pub fn set_subscription_status(state: State<'_, AppState>, id: String, status: String) -> Result<Subscription, String> {
    let conn = state.db()?;
    state.session()?;
    repo::set_subscription_status(&conn, &id, &status)
}

/* ──────────────────────────────────────────────────────────────── payments ── */

#[tauri::command]
pub fn list_payments(state: State<'_, AppState>, range: Option<PaymentRange>) -> Result<Vec<Payment>, String> {
    let conn = state.db()?;
    let gym_id = gym_id_of(&state)?;
    let (from, to) = match range {
        Some(r) => (r.from, r.to),
        None => (None, None),
    };
    repo::list_payments(&conn, &gym_id, from.as_deref(), to.as_deref()).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn add_payment(state: State<'_, AppState>, input: PaymentInput) -> Result<Payment, String> {
    let conn = state.db()?;
    let session = state.session()?;
    repo::add_payment(&conn, &session.gym_id, &input, &session.full_name)
}

#[tauri::command]
pub fn list_expenses(state: State<'_, AppState>) -> Result<Vec<Expense>, String> {
    let conn = state.db()?;
    let gym_id = gym_id_of(&state)?;
    repo::list_expenses(&conn, &gym_id).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn add_expense(state: State<'_, AppState>, input: ExpenseInput) -> Result<Expense, String> {
    let conn = state.db()?;
    let gym_id = gym_id_of(&state)?;
    repo::add_expense(&conn, &gym_id, &input)
}

#[tauri::command]
pub fn delete_expense(state: State<'_, AppState>, id: String) -> Result<(), String> {
    let conn = state.db()?;
    state.session()?;
    repo::delete_expense(&conn, &id).map_err(|e| e.to_string())
}

/* ─────────────────────────────────────────────────────────────── check-ins ── */

#[tauri::command]
pub fn list_checkins(state: State<'_, AppState>, day: Option<String>) -> Result<Vec<Checkin>, String> {
    let conn = state.db()?;
    let gym_id = gym_id_of(&state)?;
    let day = day.unwrap_or_else(db::today);
    repo::list_checkins(&conn, &gym_id, &day).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn check_in(state: State<'_, AppState>, member_id: String) -> Result<CheckinResult, String> {
    let conn = state.db()?;
    let gym_id = gym_id_of(&state)?;
    repo::check_in(&conn, &gym_id, &member_id)
}

/* ───────────────────────────────────────────────────── announcements/staff ── */

#[tauri::command]
pub fn list_announcements(state: State<'_, AppState>) -> Result<Vec<Announcement>, String> {
    let conn = state.db()?;
    let gym_id = gym_id_of(&state)?;
    repo::list_announcements(&conn, &gym_id).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn save_announcement(state: State<'_, AppState>, input: AnnouncementInput) -> Result<Announcement, String> {
    let conn = state.db()?;
    let gym_id = gym_id_of(&state)?;
    repo::save_announcement(&conn, &gym_id, &input)
}

#[tauri::command]
pub fn delete_announcement(state: State<'_, AppState>, id: String) -> Result<(), String> {
    let conn = state.db()?;
    state.session()?;
    repo::delete_announcement(&conn, &id).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn list_staff(state: State<'_, AppState>) -> Result<Vec<Staff>, String> {
    let conn = state.db()?;
    let gym_id = gym_id_of(&state)?;
    repo::list_staff(&conn, &gym_id).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn save_staff(state: State<'_, AppState>, input: StaffInput) -> Result<Staff, String> {
    let conn = state.db()?;
    let gym_id = gym_id_of(&state)?;
    repo::save_staff(&conn, &gym_id, &input)
}

#[tauri::command]
pub fn delete_staff(state: State<'_, AppState>, id: String) -> Result<(), String> {
    let conn = state.db()?;
    state.session()?;
    repo::delete_staff(&conn, &id).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn stats(state: State<'_, AppState>) -> Result<Stats, String> {
    let conn = state.db()?;
    let gym_id = gym_id_of(&state)?;
    repo::stats(&conn, &gym_id)
}

/* ────────────────────────────────────────────────────────── backup & files ── */

const BACKUP_TABLES: [(&str, &str); 8] = [
    ("plans", "plans"),
    ("members", "members"),
    ("subscriptions", "subscriptions"),
    ("payments", "payments"),
    ("expenses", "expenses"),
    ("checkins", "checkins"),
    ("announcements", "announcements"),
    ("staff", "staff"),
];

#[tauri::command]
pub fn backup_export(state: State<'_, AppState>) -> Result<String, String> {
    let conn = state.db()?;
    state.session()?;

    let mut out = serde_json::Map::new();
    out.insert("app".into(), Value::String("gymos".into()));
    out.insert("version".into(), Value::from(1));
    out.insert("exportedAt".into(), Value::String(now()));

    let gym_rows = cloud::local_rows(&conn, "gyms", "deleted_at is null").unwrap_or_default();
    if let Some(first) = gym_rows.first() {
        let encoded = cloud::encode_batch("gyms", &[first.clone()]);
        if let Some(value) = encoded.into_iter().next() {
            out.insert("gym".into(), value);
        }
    }

    for (key, table) in BACKUP_TABLES {
        let rows = cloud::local_rows(&conn, table, "deleted_at is null")?;
        out.insert(key.into(), Value::Array(cloud::encode_batch(table, &rows)));
    }

    serde_json::to_string_pretty(&Value::Object(out)).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn backup_import(state: State<'_, AppState>, json: String) -> Result<ImportSummary, String> {
    let parsed: Value = serde_json::from_str(&json).map_err(|_| "ملف النسخة الاحتياطية غير صالح".to_string())?;
    let conn = state.db()?;
    state.session()?;

    for (_, table) in BACKUP_TABLES.iter().rev() {
        conn.execute(&format!("delete from {table}"), []).ok();
    }

    if let Some(gym) = parsed.get("gym") {
        let rows: Vec<Value> = match gym {
            Value::Object(_) => vec![gym.clone()],
            Value::Array(items) => items.clone(),
            _ => Vec::new(),
        };
        if !rows.is_empty() {
            conn.execute("delete from gyms", []).ok();
            cloud::apply_remote_rows(&conn, "gyms", &rows)?;
        }
    }

    let mut members = 0i64;
    let mut subscriptions = 0i64;
    for (key, table) in BACKUP_TABLES {
        let Some(items) = parsed.get(key).and_then(|v| v.as_array()) else { continue };
        cloud::apply_remote_rows(&conn, table, items)?;
        match table {
            "members" => members = items.len() as i64,
            "subscriptions" => subscriptions = items.len() as i64,
            _ => {}
        }
    }

    Ok(ImportSummary { members, subscriptions })
}

#[tauri::command]
pub fn write_sql_file(state: State<'_, AppState>) -> Result<String, String> {
    let dir = state.data_dir.clone();
    std::fs::create_dir_all(&dir).ok();
    let path = dir.join("gym_supabase_full.sql");
    std::fs::write(&path, crate::sqlfile::SQL)
        .map_err(|e| format!("تعذّر كتابة ملف SQL: {e}"))?;
    Ok(path.to_string_lossy().to_string())
}

/* ───────────────────────────────────────────────────────────────── cloud ── */

fn cloud_config(conn: &Connection) -> CloudConfig {
    CloudConfig {
        url: db::get_setting(conn, "cloud_url"),
        anon_key: db::get_setting(conn, "cloud_anon"),
        project_ref: db::get_setting(conn, "cloud_ref"),
        email: db::get_setting(conn, "cloud_email"),
        state: db::get_setting(conn, "cloud_state").unwrap_or_else(|| "offline".into()),
        last_sync_at: db::get_setting(conn, "cloud_last_sync"),
        last_error: db::get_setting(conn, "cloud_last_error"),
        last_pull_at: db::get_setting(conn, "cloud_last_pull"),
    }
}

#[tauri::command]
pub fn cloud_status(state: State<'_, AppState>) -> Result<CloudConfig, String> {
    let conn = state.db()?;
    Ok(cloud_config(&conn))
}

fn store_token(conn: &Connection, token: &cloud::Token) -> Result<(), String> {
    db::set_setting(conn, "cloud_access", &token.access).map_err(|e| e.to_string())?;
    db::set_setting(conn, "cloud_user_id", &token.user_id).map_err(|e| e.to_string())?;
    db::set_setting(conn, "cloud_email", &token.email).map_err(|e| e.to_string())?;
    if let Some(r) = &token.refresh {
        db::set_setting(conn, "cloud_refresh", r).ok();
    }
    Ok(())
}

fn saved_token(conn: &Connection) -> Result<cloud::Token, String> {
    let access = db::get_setting(conn, "cloud_access").ok_or("سجّل الدخول إلى Supabase أولًا")?;
    Ok(cloud::Token {
        access,
        refresh: db::get_setting(conn, "cloud_refresh"),
        user_id: db::get_setting(conn, "cloud_user_id").unwrap_or_default(),
        email: db::get_setting(conn, "cloud_email").unwrap_or_default(),
    })
}

#[tauri::command]
pub async fn cloud_sign_in(state: State<'_, AppState>, input: CloudSignInInput) -> Result<CloudConfig, String> {
    let url = input.url.trim().trim_end_matches('/').to_string();
    if !url.starts_with("http") {
        return Err("رابط المشروع غير صالح (مثال: https://xxxx.supabase.co)".into());
    }
    if input.anon_key.trim().len() < 20 {
        return Err("مفتاح anon غير صالح".into());
    }

    let token = cloud::sign_in(&url, input.anon_key.trim(), &input.email, &input.password).await?;
    let client = cloud::http_client()?;

    let remote = cloud::find_remote_gym(&client, &url, input.anon_key.trim(), &token).await?;

    // local snapshot we may need for a first push
    let (local_gym_rows, dirty_payload) = {
        let conn = state.db()?;
        let gym_rows = cloud::local_rows(&conn, "gyms", "deleted_at is null").unwrap_or_default();
        let mut payload = Vec::new();
        for table in cloud::SYNC_TABLES {
            let rows = cloud::local_rows(&conn, table, "dirty = 1").unwrap_or_default();
            payload.push((table, cloud::encode_batch(table, &rows)));
        }
        (gym_rows, payload)
    };

    match remote {
        Some(gym) => {
            // Existing project → restore / pull everything.
            let remote_gym_id = gym
                .get("id")
                .and_then(|v| v.as_str())
                .ok_or("بيانات النادي السحابية غير مكتملة")?
                .to_string();

            let mut pulled: Vec<(String, Vec<Value>)> = Vec::new();
            for table in cloud::SYNC_TABLES {
                let rows = cloud::fetch_rows(&client, &url, input.anon_key.trim(), &token, table, &remote_gym_id).await?;
                pulled.push((table.to_string(), rows));
            }

            let conn = state.db()?;
            // Make sure a local owner account can log in offline afterwards.
            let users: i64 = conn.query_row("select count(*) from users", [], |r| r.get(0)).unwrap_or(0);
            if users == 0 {
                let hash = security::hash_password(&input.password)?;
                let full_name = input.email.split('@').next().unwrap_or("المالك").to_string();
                conn.execute(
                    "insert into users (id, email, full_name, password_hash, role, created_at)
                     values (?1, ?2, ?3, ?4, 'owner', ?5)",
                    params![db::uid(), security::normalize_email(&input.email), full_name, hash, now()],
                )
                .map_err(|e| format!("تعذّر إنشاء الحساب المحلي: {e}"))?;
            }

            // Replace local data with the cloud copy.
            for table in [
                "checkins", "payments", "subscriptions", "expenses", "announcements", "staff",
                "members", "plans", "gyms",
            ] {
                conn.execute(&format!("delete from {table}"), []).ok();
            }
            for (table, rows) in &pulled {
                cloud::apply_remote_rows(&conn, table, rows)?;
            }

            db::set_setting(&conn, "cloud_url", &url).map_err(|e| e.to_string())?;
            db::set_setting(&conn, "cloud_anon", input.anon_key.trim()).map_err(|e| e.to_string())?;
            db::set_setting(
                &conn,
                "cloud_ref",
                &url.replace("https://", "")
                    .replace("http://", "")
                    .split('.')
                    .next()
                    .unwrap_or("project")
                    .to_string(),
            )
            .ok();
            store_token(&conn, &token)?;
            db::set_setting(&conn, "cloud_state", "linked").ok();
            db::set_setting(&conn, "cloud_last_pull", &now()).ok();
            db::del_setting(&conn, "cloud_last_error");

            // Sign the local owner in with the freshly restored gym.
            if let Some(g) = repo::load_gym(&conn) {
                let user: Option<(String, String, String, String)> = conn
                    .query_row("select id, email, full_name, role from users limit 1", [], |r| {
                        Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?))
                    })
                    .optional()
                    .map_err(|e| e.to_string())?;
                if let Some((user_id, email, full_name, role)) = user {
                    if let Ok(mut guard) = state.session.lock() {
                        *guard = Some(Session { user_id, email, full_name, role, gym_id: g.id });
                    }
                }
            }

            Ok(cloud_config(&conn))
        }
        None => {
            // Fresh Supabase project → push the local gym and its data.
            let Some(first) = local_gym_rows.first() else {
                return Err("لا توجد بيانات محلية لرفعها".into());
            };
            let mut gym_payload = cloud::encode_batch("gyms", &[first.clone()]);
            if let Some(obj) = gym_payload.first_mut().and_then(|v| v.as_object_mut()) {
                obj.insert("owner_id".into(), Value::String(token.user_id.clone()));
            }
            cloud::upsert_rows(&client, &url, input.anon_key.trim(), &token, "gyms", &gym_payload).await?;

            for (table, rows) in &dirty_payload {
                if *table == "gyms" {
                    continue;
                }
                cloud::upsert_rows(&client, &url, input.anon_key.trim(), &token, table, rows).await?;
            }

            let conn = state.db()?;
            let user_id = token.user_id.clone();
            conn.execute("update gyms set owner_id = ?1, dirty = 0", params![user_id]).ok();
            for (table, _) in &dirty_payload {
                cloud::mark_clean(&conn, table).ok();
            }
            db::set_setting(&conn, "cloud_url", &url).map_err(|e| e.to_string())?;
            db::set_setting(&conn, "cloud_anon", input.anon_key.trim()).map_err(|e| e.to_string())?;
            db::set_setting(
                &conn,
                "cloud_ref",
                url.replace("https://", "").replace("http://", "").split('.').next().unwrap_or("project"),
            )
            .ok();
            store_token(&conn, &token)?;
            db::set_setting(&conn, "cloud_state", "linked").ok();
            db::set_setting(&conn, "cloud_last_sync", &now()).ok();
            db::del_setting(&conn, "cloud_last_error");

            Ok(cloud_config(&conn))
        }
    }
}

#[tauri::command]
pub async fn cloud_push(state: State<'_, AppState>) -> Result<CloudConfig, String> {
    let (url, anon, token, payload) = {
        let conn = state.db()?;
        let url = db::get_setting(&conn, "cloud_url").ok_or("لا يوجد اتصال بـ Supabase")?;
        let anon = db::get_setting(&conn, "cloud_anon").ok_or("لا يوجد اتصال بـ Supabase")?;
        let token = saved_token(&conn)?;
        let mut payload = Vec::new();
        for table in cloud::SYNC_TABLES {
            let rows = cloud::local_rows(&conn, table, "dirty = 1")?;
            payload.push((table, cloud::encode_batch(table, &rows)));
        }
        (url, anon, token, payload)
    };

    let client = cloud::http_client()?;
    let mut outcome: Result<(), String> = Ok(());
    for (table, rows) in &payload {
        if let Err(e) = cloud::upsert_rows(&client, &url, &anon, &token, table, rows).await {
            outcome = Err(e);
            break;
        }
    }

    let conn = state.db()?;
    match outcome {
        Ok(()) => {
            for (table, _) in &payload {
                cloud::mark_clean(&conn, table).ok();
            }
            db::set_setting(&conn, "cloud_last_sync", &now()).ok();
            db::set_setting(&conn, "cloud_state", "linked").ok();
            db::del_setting(&conn, "cloud_last_error");
            Ok(cloud_config(&conn))
        }
        Err(e) => {
            db::set_setting(&conn, "cloud_state", "error").ok();
            db::set_setting(&conn, "cloud_last_error", &e).ok();
            Err(e)
        }
    }
}

#[tauri::command]
pub async fn cloud_pull(state: State<'_, AppState>) -> Result<CloudConfig, String> {
    let (url, anon, token, gym_id) = {
        let conn = state.db()?;
        let url = db::get_setting(&conn, "cloud_url").ok_or("لا يوجد اتصال بـ Supabase")?;
        let anon = db::get_setting(&conn, "cloud_anon").ok_or("لا يوجد اتصال بـ Supabase")?;
        let token = saved_token(&conn)?;
        let gym_id = conn
            .query_row("select id from gyms where deleted_at is null limit 1", [], |r| r.get::<_, String>(0))
            .optional()
            .ok()
            .flatten()
            .ok_or("لا يوجد نادٍ محلي")?;
        (url, anon, token, gym_id)
    };

    let client = cloud::http_client()?;
    let mut pulled: Vec<(String, Vec<Value>)> = Vec::new();
    for table in cloud::SYNC_TABLES {
        let rows = cloud::fetch_rows(&client, &url, &anon, &token, table, &gym_id).await?;
        pulled.push((table.to_string(), rows));
    }

    let conn = state.db()?;
    for (table, rows) in &pulled {
        cloud::apply_remote_rows(&conn, table, rows)?;
    }
    db::set_setting(&conn, "cloud_last_pull", &now()).ok();
    db::set_setting(&conn, "cloud_state", "linked").ok();
    db::del_setting(&conn, "cloud_last_error");
    Ok(cloud_config(&conn))
}

#[tauri::command]
pub fn cloud_disconnect(state: State<'_, AppState>) -> Result<CloudConfig, String> {
    let conn = state.db()?;
    for key in ["cloud_url", "cloud_anon", "cloud_ref", "cloud_email", "cloud_access",
                "cloud_refresh", "cloud_user_id", "cloud_last_sync", "cloud_last_pull",
                "cloud_last_error"] {
        db::del_setting(&conn, key);
    }
    db::set_setting(&conn, "cloud_state", "offline").ok();
    Ok(cloud_config(&conn))
}

/* ────────────────────────────────────────────────────────────────── demo ── */

#[tauri::command]
pub fn load_demo(state: State<'_, AppState>) -> Result<Bootstrap, String> {
    let conn = state.db()?;
    let users: i64 = conn.query_row("select count(*) from users", [], |r| r.get(0)).unwrap_or(0);
    if users > 0 {
        return Err("لا يمكن تحميل البيانات التجريبية بعد إنشاء الحساب".into());
    }

    let email = "owner@atlas.dz".to_string();
    let hash = security::hash_password("demo1234")?;
    let user_id = db::uid();
    let ts = now();
    conn.execute(
        "insert into users (id, email, full_name, password_hash, role, created_at)
         values (?1, ?2, ?3, ?4, 'owner', ?5)",
        params![user_id, email, "مالك النادي", hash, ts],
    )
    .map_err(|e| e.to_string())?;

    let gym_id = repo::create_gym(&conn, &user_id, "نادي أطلس للحديد", "atlas-gym", Some("تلمسان"))
        .map_err(|e| e.to_string())?;
    repo::seed_plans(&conn, &gym_id).map_err(|e| e.to_string())?;

    let names = [
        "ياسين بومدين", "أمين قصوري", "سارة بن عمر", "بلال حمدي", "نور الهدى زروقي",
        "إسلام منصوري", "خالد بوعلام", "مريم عيساوي", "رياض شرفي", "سفيان بلحاج",
        "لينة مرابط", "عبد الرحمن صديقي",
    ];
    let plans = repo::list_plans(&conn, &gym_id).map_err(|e| e.to_string())?;
    let offsets = [-70i64, -18, -85, -4, -55, -28, -92, -10, -43, -66, -22, -2];

    if plans.is_empty() {
        return Err("تعذّر إنشاء العروض الافتراضية".into());
    }

    for (i, name) in names.iter().enumerate() {
        let member = repo::save_member(
            &conn,
            &gym_id,
            &MemberInput {
                id: None,
                code: None,
                full_name: name.to_string(),
                phone: Some(format!("05{:02} {:02} {:02} {:02}", 50 + i, 10 + i, 20 + i, 30 + i)),
                email: None,
                gender: None,
                birth_date: None,
                goal: Some(["تضخيم", "إنقاص وزن", "لياقة", "تقوية"][i % 4].to_string()),
                notes: None,
            },
        )?;

        if let Some(plan) = plans.get(i % plans.len()) {
            let input = NewSubscriptionInput {
                member_id: member.id.clone(),
                plan_id: Some(plan.id.clone()),
                start_date: Some(db::add_days(&db::today(), offsets[i % offsets.len()])),
                price: None,
                discount: None,
                method: Some("cash".into()),
                note: None,
            };
            repo::create_subscription(&conn, &gym_id, &input, "مالك النادي").ok();
        }
    }

    // attendance for the last five days
    let members = repo::list_members(&conn, &gym_id, "").map_err(|e| e.to_string())?;
    for day in 0..5i64 {
        let date = db::add_days(&db::today(), -day);
        for (i, m) in members.iter().enumerate() {
            if (i + day as usize) % 3 == 0 {
                conn.execute(
                    "insert into checkins (id, gym_id, member_id, at, source, created_at, updated_at, dirty)
                     values (?1, ?2, ?3, ?4, 'manual', ?4, ?4, 1)",
                    params![
                        db::uid(), gym_id, m.id,
                        format!("{}T{:02}:00:00Z", date, 8 + (i % 12))
                    ],
                )
                .ok();
            }
        }
    }

    repo::save_announcement(
        &conn,
        &gym_id,
        &AnnouncementInput {
            id: None,
            title: "عرض خاص".into(),
            body: "اشتراك 3 أشهر + حصة مع مدرب مجانًا.".into(),
            pinned: Some(true),
            published: Some(true),
        },
    )
    .ok();

    repo::save_staff(
        &conn,
        &gym_id,
        &StaffInput {
            id: None,
            full_name: "كريم (مدرب)".into(),
            email: None,
            phone: Some("0555 44 33 22".into()),
            role: Some("trainer".into()),
            active: Some(true),
        },
    )
    .ok();

    let session = Session {
        user_id,
        email,
        full_name: "مالك النادي".into(),
        role: "owner".into(),
        gym_id,
    };
    if let Ok(mut guard) = state.session.lock() {
        *guard = Some(session.clone());
    }
    Ok(bootstrap_inner(&conn, Some(session)))
}
