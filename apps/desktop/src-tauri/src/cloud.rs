//! Supabase integration: Auth (email + password), PostgREST push/pull.
//!
//! The local database uses the exact same column names as the Postgres schema,
//! so a sync is `select * from <table>` → JSON → `POST /rest/v1/<table>`
//! with `Prefer: resolution=merge-duplicates` (upsert on primary key).

use reqwest::{Client, Method};
use rusqlite::Connection;
use serde_json::{json, Map, Value};
use std::time::Duration;

/// Tables mirrored to the cloud, in dependency order (parents first).
pub const SYNC_TABLES: [&str; 9] = [
    "gyms", "plans", "members", "subscriptions", "payments", "expenses", "checkins",
    "announcements", "staff",
];

#[derive(Debug, Clone)]
pub struct Token {
    pub access: String,
    pub refresh: Option<String>,
    pub user_id: String,
    pub email: String,
}

/// Public constructor used by the command layer.
pub fn http_client() -> Result<Client, String> {
    client()
}

fn client() -> Result<Client, String> {
    Client::builder()
        .timeout(Duration::from_secs(45))
        .build()
        .map_err(|e| format!("تعذّر تهيئة عميل الشبكة: {e}"))
}

fn text_of(v: &Value, key: &str) -> Option<String> {
    v.get(key).and_then(|x| x.as_str()).map(|s| s.to_string())
}

/// Password grant against Supabase Auth.
pub async fn sign_in(url: &str, anon: &str, email: &str, password: &str) -> Result<Token, String> {
    let c = client()?;
    let endpoint = format!("{}/auth/v1/token?grant_type=password", url.trim_end_matches('/'));
    let res = c
        .post(&endpoint)
        .header("apikey", anon)
        .header("Content-Type", "application/json")
        .json(&json!({ "email": email, "password": password }))
        .send()
        .await
        .map_err(|e| format!("لا يمكن الاتصال بـ Supabase: {e}"))?;

    let status = res.status();
    let body: Value = res.json().await.unwrap_or(Value::Null);

    if !status.is_success() {
        let msg = text_of(&body, "error_description")
            .or_else(|| text_of(&body, "msg"))
            .or_else(|| text_of(&body, "error"))
            .unwrap_or_else(|| "بيانات الدخول غير صحيحة".into());
        return Err(format!("فشل الدخول إلى Supabase: {msg}"));
    }

    let access = text_of(&body, "access_token").ok_or("لم يُرجع Supabase رمز الدخول")?;
    let refresh = text_of(&body, "refresh_token");
    let user_id = body
        .get("user")
        .and_then(|u| u.get("id"))
        .and_then(|v| v.as_str())
        .ok_or("لم يُرجع Supabase معرّف المستخدم")?
        .to_string();

    Ok(Token { access, refresh, user_id, email: email.to_string() })
}

async fn rest(
    c: &Client,
    method: Method,
    url: &str,
    anon: &str,
    token: &str,
    path: &str,
    body: Option<&Value>,
    prefer: Option<&str>,
) -> Result<Value, String> {
    let endpoint = format!("{}/rest/v1/{}", url.trim_end_matches('/'), path);
    let mut req = c
        .request(method, endpoint)
        .header("apikey", anon)
        .header("Authorization", format!("Bearer {token}"))
        .header("Content-Type", "application/json");
    if let Some(p) = prefer {
        req = req.header("Prefer", p);
    }
    if let Some(b) = body {
        req = req.json(b);
    }
    let res = req.send().await.map_err(|e| format!("خطأ شبكة: {e}"))?;
    let status = res.status();
    let text = res.text().await.unwrap_or_default();

    if !status.is_success() {
        let msg = serde_json::from_str::<Value>(&text)
            .ok()
            .and_then(|v| {
                text_of(&v, "message")
                    .or_else(|| text_of(&v, "details"))
                    .or_else(|| text_of(&v, "hint"))
            })
            .unwrap_or_else(|| text.chars().take(180).collect());
        return Err(format!("Supabase {status}: {msg}"));
    }

    if text.trim().is_empty() {
        return Ok(Value::Null);
    }
    Ok(serde_json::from_str(&text).unwrap_or(Value::Null))
}

pub async fn find_remote_gym(c: &Client, url: &str, anon: &str, t: &Token) -> Result<Option<Value>, String> {
    let rows = rest(
        c,
        Method::GET,
        url,
        anon,
        &t.access,
        &format!("gyms?owner_id=eq.{}&select=*", t.user_id),
        None,
        None,
    )
    .await?;
    Ok(rows.as_array().and_then(|a| a.first()).cloned())
}

pub async fn upsert_rows(c: &Client, url: &str, anon: &str, t: &Token, table: &str, rows: &[Value]) -> Result<(), String> {
    if rows.is_empty() {
        return Ok(());
    }
    // chunk to keep request bodies reasonable
    for chunk in rows.chunks(200) {
        rest(
            c,
            Method::POST,
            url,
            anon,
            &t.access,
            &format!("{table}?on_conflict=id"),
            Some(&Value::Array(chunk.to_vec())),
            Some("resolution=merge-duplicates,return=minimal"),
        )
        .await?;
    }
    Ok(())
}

pub async fn fetch_rows(
    c: &Client,
    url: &str,
    anon: &str,
    t: &Token,
    table: &str,
    gym_id: &str,
) -> Result<Vec<Value>, String> {
    let path = if table == "gyms" {
        format!("gyms?id=eq.{gym_id}&select=*")
    } else {
        format!("{table}?gym_id=eq.{gym_id}&select=*")
    };
    let rows = rest(c, Method::GET, url, anon, &t.access, &path, None, None).await?;
    Ok(rows.as_array().cloned().unwrap_or_default())
}

/// Columns that Postgres stores as `boolean` but SQLite stores as `0/1`.
fn bool_cols(table: &str) -> &'static [&'static str] {
    match table {
        "gyms" => &["is_open", "portal_enabled"],
        "plans" => &["active"],
        "announcements" => &["pinned", "published"],
        "staff" => &["active"],
        _ => &[],
    }
}

/// Builds the JSON payload for one local row, ready for PostgREST.
fn encode_row(table: &str, row: &Map<String, Value>) -> Map<String, Value> {
    let mut out = Map::new();
    for (k, v) in row {
        if k == "dirty" {
            continue; // local-only bookkeeping column
        }
        if bool_cols(table).contains(&k.as_str()) {
            out.insert(k.clone(), Value::Bool(v.as_i64().unwrap_or(0) != 0));
            continue;
        }
        if table == "gyms" && k == "open_days" {
            let parsed: Vec<Value> = v
                .as_str()
                .unwrap_or_default()
                .split(',')
                .filter_map(|x| x.trim().parse::<i64>().ok())
                .map(|n| json!(n))
                .collect();
            out.insert(k.clone(), Value::Array(parsed));
            continue;
        }
        if table == "gyms" && k == "theme" {
            let theme = v
                .as_str()
                .and_then(|s| serde_json::from_str::<Value>(s).ok())
                .unwrap_or_else(|| json!({}));
            out.insert(k.clone(), theme);
            continue;
        }
        out.insert(k.clone(), v.clone());
    }
    out
}

/// Reads every row of `table` matching `where_clause` as JSON objects.
pub fn local_rows(conn: &Connection, table: &str, where_clause: &str) -> Result<Vec<Map<String, Value>>, String> {
    let sql = format!("select * from {table} where {where_clause}");
    let mut stmt = conn.prepare(&sql).map_err(|e| e.to_string())?;
    let cols: Vec<String> = stmt.column_names().iter().map(|s| s.to_string()).collect();
    let mut rows = stmt.query([]).map_err(|e| e.to_string())?;
    let mut out = Vec::new();

    while let Some(row) = rows.next().map_err(|e| e.to_string())? {
        let mut map = Map::new();
        for (i, col) in cols.iter().enumerate() {
            let value = match row.get_ref(i).map_err(|e| e.to_string())? {
                rusqlite::types::ValueRef::Null => Value::Null,
                rusqlite::types::ValueRef::Integer(n) => json!(n),
                rusqlite::types::ValueRef::Real(f) => json!(f),
                rusqlite::types::ValueRef::Text(t) => json!(String::from_utf8_lossy(t).to_string()),
                rusqlite::types::ValueRef::Blob(_) => Value::Null,
            };
            map.insert(col.clone(), value);
        }
        out.push(map);
    }
    Ok(out)
}

pub fn encode_batch(table: &str, rows: &[Map<String, Value>]) -> Vec<Value> {
    rows.iter().map(|r| Value::Object(encode_row(table, r))).collect()
}

/// Upserts remote rows into the local database (used by "pull"/"restore").
pub fn apply_remote_rows(conn: &Connection, table: &str, rows: &[Value]) -> Result<usize, String> {
    let mut applied = 0usize;

    let local_cols: Vec<String> = {
        let sql = format!("select * from {table} limit 0");
        let stmt = conn.prepare(&sql).map_err(|e| e.to_string())?;
        stmt.column_names().iter().map(|s| s.to_string()).collect()
    };

    for row in rows {
        let Some(obj) = row.as_object() else { continue };
        let mut cols: Vec<String> = Vec::new();
        let mut vals: Vec<rusqlite::types::Value> = Vec::new();

        for (k, v) in obj {
            if !local_cols.contains(k) || k == "dirty" {
                continue;
            }
            let value = if v.is_null() {
                rusqlite::types::Value::Null
            } else if let Some(b) = v.as_bool() {
                rusqlite::types::Value::Integer(if b { 1 } else { 0 })
            } else if let Some(n) = v.as_i64() {
                rusqlite::types::Value::Integer(n)
            } else if let Some(f) = v.as_f64() {
                rusqlite::types::Value::Real(f)
            } else if table == "gyms" && k == "open_days" {
                let joined = v
                    .as_array()
                    .map(|a| a.iter().filter_map(|x| x.as_i64()).map(|x| x.to_string()).collect::<Vec<_>>().join(","))
                    .unwrap_or_default();
                rusqlite::types::Value::Text(joined)
            } else if let Some(s) = v.as_str() {
                rusqlite::types::Value::Text(s.to_string())
            } else {
                rusqlite::types::Value::Text(v.to_string())
            };
            cols.push(k.clone());
            vals.push(value);
        }

        if cols.is_empty() {
            continue;
        }
        cols.push("dirty".to_string());
        vals.push(rusqlite::types::Value::Integer(0));

        let placeholders = (1..=cols.len())
            .map(|i| format!("?{i}"))
            .collect::<Vec<_>>()
            .join(", ");
        let sql = format!(
            "insert or replace into {table} ({}) values ({placeholders})",
            cols.join(", ")
        );
        conn.execute(&sql, rusqlite::params_from_iter(vals))
            .map_err(|e| format!("تعذّر تطبيق بيانات {table}: {e}"))?;
        applied += 1;
    }

    Ok(applied)
}

pub fn mark_clean(conn: &Connection, table: &str) -> Result<(), String> {
    conn.execute(&format!("update {table} set dirty = 0 where dirty = 1"), [])
        .map_err(|e| e.to_string())?;
    Ok(())
}
