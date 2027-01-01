//! Supabase sync engine (offline-first).
//!
//! - PUSH: every local mutation lands in `sync_outbox`; we POST each payload to
//!   PostgREST with merge-duplicates (upsert by id), then mark it synced.
//! - PULL: GET each table and upsert locally (last-write-wins by row version;
//!   the cloud row simply overwrites the local row with the same id).
//! - The desktop uses the **service_role** key (stored in the OS credential
//!   vault, never in the database file). The public website only ever gets
//!   the anon key with heavily restricted RLS policies.

use crate::db::{Db, Res};
use rusqlite::params;
use serde_json::{json, Value};

#[derive(Clone, Default)]
pub struct SupabaseCfg {
    pub url: String,
    pub service_key: String,
    pub anon_key: String,
}

const SYNC_TABLES: &[&str] = &[
    "gym_settings", "branches", "members", "plans", "subscriptions", "payments", "attendance",
    "trainers", "classes", "products", "sales", "sale_items", "expenses",
    "announcements", "audit_log", "trial_bookings", "programs", "body_logs", "workout_logs",
];

fn client() -> Res<reqwest::blocking::Client> {
    reqwest::blocking::Client::builder()
        .timeout(std::time::Duration::from_secs(8))
        .build()
        .map_err(|e| e.to_string())
}

fn base(cfg: &SupabaseCfg) -> String {
    cfg.url.trim().trim_end_matches('/').to_string()
}

fn service_headers(cfg: &SupabaseCfg) -> Res<reqwest::header::HeaderMap> {
    let mut h = reqwest::header::HeaderMap::new();
    let key = cfg.service_key.trim();
    h.insert("apikey", key.parse().map_err(|_| "invalid service key")?);
    h.insert(
        "Authorization",
        format!("Bearer {key}").parse().map_err(|_| "invalid auth header")?,
    );
    Ok(h)
}

/// GET /rest/v1/gym_settings?select=id&limit=1 — proves URL+key+schema work.
pub fn test_connection(cfg: &SupabaseCfg) -> Result<String, String> {
    let c = client()?;
    let url = format!("{}/rest/v1/gym_settings?select=id&limit=1", base(cfg));
    let resp = c
        .get(&url)
        .headers(service_headers(cfg)?)
        .send()
        .map_err(|e| format!("network: {e}"))?;
    let status = resp.status();
    if status.is_success() {
        Ok("OK".to_string())
    } else {
        let body = resp.text().unwrap_or_default();
        Err(format!("HTTP {status}: {}", truncate(&body, 220)))
    }
}

/// Verify owner credentials against Supabase Auth (password grant).
/// Returns the access token on success.
pub fn sign_in(cfg: &SupabaseCfg, email: &str, password: &str) -> Result<String, String> {
    let c = client()?;
    let anon = if cfg.anon_key.trim().is_empty() {
        cfg.service_key.trim()
    } else {
        cfg.anon_key.trim()
    };
    let url = format!("{}/auth/v1/token?grant_type=password", base(cfg));
    let resp = c
        .post(&url)
        .header("apikey", anon)
        .json(&json!({"email": email, "password": password}))
        .send()
        .map_err(|e| format!("network: {e}"))?;
    let status = resp.status();
    if !status.is_success() {
        let body = resp.text().unwrap_or_default();
        return Err(format!("HTTP {}: {}", status, truncate(&body, 220)));
    }
    let v: Value = resp.json().map_err(|e| e.to_string())?;
    v.get("access_token")
        .and_then(|t| t.as_str())
        .map(|s| s.to_string())
        .ok_or_else(|| "no access_token in response".to_string())
}

/// Push all pending outbox operations. Returns (pushed, failed).
pub fn push_pending(db: &Db, cfg: &SupabaseCfg) -> (usize, usize) {
    let ops = db.pending_ops();
    let c = match client() {
        Ok(c) => c,
        Err(_) => return (0, ops.len()),
    };
    let (mut ok, mut fail) = (0usize, 0usize);
    let mut consecutive_fail = 0usize;
    for op in &ops {
        let payload: Value = serde_json::from_str(&op.payload).unwrap_or(Value::Null);
        let url = format!("{}/rest/v1/{}", base(cfg), op.table_name);
        let result = (|| -> Result<(), String> {
            let mut h = service_headers(cfg)?;
            h.insert("Content-Type", "application/json".parse().unwrap());
            h.insert(
                "Prefer",
                "resolution=merge-duplicates,return=minimal".parse().unwrap(),
            );
            let resp = c
                .post(&url)
                .headers(h)
                .json(&payload)
                .send()
                .map_err(|e| e.to_string())?;
            if resp.status().is_success() || resp.status().as_u16() == 201 {
                Ok(())
            } else {
                Err(format!("HTTP {}", resp.status()))
            }
        })();
        match result {
            Ok(()) => {
                db.mark_synced(op.id);
                ok += 1;
                consecutive_fail = 0;
            }
            Err(_) => {
                fail += 1;
                consecutive_fail += 1;
                if consecutive_fail >= 3 {
                    // Likely offline: stop hammering the network, keep the rest queued.
                    fail += ops.len().saturating_sub(ok + fail);
                    break;
                }
            }
        }
    }
    (ok, fail)
}

/// Column lists per table for generic upserts on pull.
fn columns(table: &str) -> Option<Vec<&'static str>> {
    Some(match table {
        "gym_settings" => vec!["id","name","tagline_en","tagline_fr","logo_url","hero_image_url","primary_color","currency","language","timezone","opens_at","closes_at","is_open","open_mode","address","phone","whatsapp","instagram","facebook","google_maps_url","updated_by_email","payment_link","checkin_cooldown_minutes","created_at","updated_at"],
        "branches" => vec!["id","name","city","address","phone","is_main","created_at","updated_at","deleted_at"],
        "members" => vec!["id","full_name","phone","email","birth_date","gender","photo_url","medical_notes","notes","member_code","branch_id","created_at","updated_at","deleted_at"],
        "plans" => vec!["id","name_en","name_fr","description_en","description_fr","price","duration_days","sessions_count","is_active","sort_order","payment_link","created_at","updated_at","deleted_at"],
        "subscriptions" => vec!["id","member_id","plan_id","price_snapshot","start_date","end_date","status","frozen_from","frozen_days","notes","created_at","updated_at","deleted_at"],
        "payments" => vec!["id","subscription_id","member_id","amount","method","paid_at","receipt_no","recorded_by_email","note","branch_id","created_at","updated_at","deleted_at"],
        "attendance" => vec!["id","member_id","checked_at","method","recorded_by_email","created_at","updated_at","deleted_at"],
        "trainers" => vec!["id","full_name","photo_url","specialties_en","specialties_fr","bio_en","bio_fr","is_active","sort_order","created_at","updated_at","deleted_at"],
        "classes" => vec!["id","trainer_id","title_en","title_fr","day_of_week","start_time","end_time","capacity","room","is_active","created_at","updated_at","deleted_at"],
        "products" => vec!["id","name","sku","price","cost_price","stock","is_active","created_at","updated_at","deleted_at"],
        "sales" => vec!["id","total","method","sold_at","recorded_by_email","created_at","updated_at","deleted_at"],
        "sale_items" => vec!["id","sale_id","product_id","product_name","unit_price","quantity","line_total","created_at","updated_at"],
        "expenses" => vec!["id","title","category","amount","spent_at","note","recorded_by_email","created_at","updated_at","deleted_at"],
        "announcements" => vec!["id","title_en","title_fr","body_en","body_fr","is_published","published_at","expires_at","created_at","updated_at","deleted_at"],
        "audit_log" => vec!["id","actor_email","action","entity","entity_id","details","created_at"],
        "trial_bookings" => vec!["id","kind","name","phone","email","message","class_title","booking_date","status","created_at","updated_at","deleted_at"],
        "programs" => vec!["id","plan_id","title_en","title_fr","body_en","body_fr","is_active","sort_order","created_at","updated_at","deleted_at"],
        "body_logs" => vec!["id","member_id","log_date","weight_kg","note","created_at","updated_at","deleted_at"],
        "workout_logs" => vec!["id","member_id","log_date","exercise","detail","created_at","updated_at","deleted_at"],
        _ => return None,
    })
}

fn to_sqlite(v: &Value) -> rusqlite::types::Value {
    use rusqlite::types::Value as SV;
    match v {
        Value::Null => SV::Null,
        Value::Bool(b) => SV::Integer(if *b { 1 } else { 0 }),
        Value::Number(n) => {
            if let Some(i) = n.as_i64() {
                SV::Integer(i)
            } else if let Some(f) = n.as_f64() {
                SV::Real(f)
            } else {
                SV::Null
            }
        }
        Value::String(s) => SV::Text(s.clone()),
        other => SV::Text(other.to_string()),
    }
}

fn upsert_row(db: &Db, table: &str, row: &Value) -> Result<(), String> {
    let cols = columns(table).ok_or("unknown table")?;
    let present: Vec<&str> = cols
        .iter()
        .copied()
        .filter(|c| row.get(*c).is_some())
        .collect();
    if present.is_empty() || row.get("id").is_none() {
        return Ok(());
    }
    let col_list = present.join(",");
    let placeholders = present
        .iter()
        .enumerate()
        .map(|(i, _)| format!("?{}", i + 1))
        .collect::<Vec<_>>()
        .join(",");
    let updates = present
        .iter()
        .filter(|c| **c != "id")
        .map(|c| format!("{c}=excluded.{c}"))
        .collect::<Vec<_>>()
        .join(",");
    let sql = format!(
        "INSERT INTO {table}({col_list}) VALUES({placeholders}) ON CONFLICT(id) DO UPDATE SET {updates}"
    );
    let vals: Vec<rusqlite::types::Value> = present.iter().map(|c| to_sqlite(&row[*c])).collect();
    db.conn
        .execute(&sql, rusqlite::params_from_iter(vals.iter()))
        .map_err(|e| e.to_string())?;
    Ok(())
}

/// Pull every table from Supabase into the local SQLite DB.
pub fn pull_all(db: &Db, cfg: &SupabaseCfg) -> Result<usize, String> {
    let c = client()?;
    let headers = service_headers(cfg)?;
    let mut total = 0usize;
    for table in SYNC_TABLES {
        // Paginated pull: PostgREST caps responses, so page with offset until
        // a short page arrives (large payment/attendance histories included).
        // Parents first is handled by SYNC_TABLES order; FKs are not enforced
        // by default in SQLite so ordering hiccups are harmless locally.
        const PAGE: usize = 1000;
        let mut offset = 0usize;
        loop {
            let url = format!(
                "{}/rest/v1/{}?select=*&limit={}&offset={}",
                base(cfg), table, PAGE, offset
            );
            let resp = c
                .get(&url)
                .headers(headers.clone())
                .send()
                .map_err(|e| format!("{table}: network {e}"))?;
            if !resp.status().is_success() {
                return Err(format!("{table}: HTTP {}", resp.status()));
            }
            let rows: Value = resp.json().map_err(|e| format!("{table}: {e}"))?;
            let mut count = 0usize;
            if let Some(arr) = rows.as_array() {
                for row in arr {
                    let _ = upsert_row(db, table, row);
                    total += 1;
                    count += 1;
                }
            }
            if count < PAGE {
                break;
            }
            offset += PAGE;
        }
    }
    Ok(total)
}

/// Full sync: push local changes, then pull cloud changes.
pub fn sync_now(db: &Db, cfg: &SupabaseCfg) -> String {
    let (pushed, failed) = push_pending(db, cfg);
    match pull_all(db, cfg) {
        Ok(pulled) => format!("push={pushed} fail={failed} pull={pulled}"),
        Err(e) => format!("push={pushed} fail={failed} pull_error={e}"),
    }
}

/// Recovery flow: verify Supabase Auth credentials, then rebuild the local DB.
pub fn recover(db: &Db, cfg: &SupabaseCfg, email: &str, password: &str) -> Result<String, String> {
    let _token = sign_in(cfg, email, password)?;
    test_connection(cfg)?;
    let pulled = pull_all(db, cfg)?;
    Ok(format!("pulled={pulled}"))
}

// --OS credential vault (Windows Credential Manager / macOS Keychain / Linux secret service)
fn vault_get(account: &str) -> Option<String> {
    keyring::Entry::new("GymFlow", account)
        .ok()
        .and_then(|e| e.get_password().ok())
}

fn vault_set(account: &str, value: &str) {
    if let Ok(e) = keyring::Entry::new("GymFlow", account) {
        let _ = e.set_password(value);
    }
}

pub fn save_cfg(cfg: &SupabaseCfg) {
    vault_set("supabase_url", cfg.url.trim());
    vault_set("supabase_service_key", cfg.service_key.trim());
    vault_set("supabase_anon_key", cfg.anon_key.trim());
}

pub fn load_cfg() -> Option<SupabaseCfg> {
    let url = vault_get("supabase_url")?;
    if url.is_empty() {
        return None;
    }
    Some(SupabaseCfg {
        url,
        service_key: vault_get("supabase_service_key").unwrap_or_default(),
        anon_key: vault_get("supabase_anon_key").unwrap_or_default(),
    })
}

pub fn cfg_is_set() -> bool {
    load_cfg().map(|c| !c.url.is_empty() && !c.service_key.is_empty()).unwrap_or(false)
}

// Small helper kept for error messages.
fn truncate(s: &str, n: usize) -> String {
    if s.chars().count() <= n {
        s.to_string()
    } else {
        s.chars().take(n).collect::<String>() + "..."
    }
}

/// SQL the owner pastes into Supabase SQL Editor (same file shipped in repo).
/// The desktop embeds the wizard instructions; the canonical schema lives at
/// supabase/schema.sql — this constant is only a fallback pointer text.
pub const SCHEMA_FILE_HINT: &str = "supabase/schema.sql";
