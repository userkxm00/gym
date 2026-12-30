//! All SQL lives here. Commands stay thin: lock the connection, call a repo
//! function, map errors to Arabic messages.

use crate::db::{add_days, days_left, now, today, uid};
use chrono::Datelike;
use crate::models::*;
use rusqlite::{params, Connection, OptionalExtension, Row};
use serde_json::Value;

fn b(v: i64) -> bool {
    v != 0
}

/* ─────────────────────────────────────────────────────────────────── gyms ── */

const GYM_COLS: &str = "id, name, slug, logo_url, phone, address, city, country, timezone, \
                        currency, open_time, close_time, status_mode, is_open, open_days, notice, \
                        theme, portal_enabled";

fn gym_from_row(r: &Row<'_>) -> rusqlite::Result<Gym> {
    let open_days: String = r.get(14)?;
    let theme: String = r.get(16)?;
    Ok(Gym {
        id: r.get(0)?,
        name: r.get(1)?,
        slug: r.get(2)?,
        logo_url: r.get(3)?,
        phone: r.get(4)?,
        address: r.get(5)?,
        city: r.get(6)?,
        country: r.get(7)?,
        timezone: r.get(8)?,
        currency: r.get(9)?,
        open_time: r.get(10)?,
        close_time: r.get(11)?,
        status_mode: r.get(12)?,
        is_open: b(r.get(13)?),
        open_days: open_days
            .split(',')
            .filter_map(|x| x.trim().parse::<i64>().ok())
            .collect(),
        notice: r.get(15)?,
        theme: serde_json::from_str(&theme).unwrap_or_default(),
        portal_enabled: b(r.get(17)?),
    })
}

pub fn load_gym(conn: &Connection) -> Option<Gym> {
    conn.query_row(
        &format!("select {GYM_COLS} from gyms where deleted_at is null order by created_at asc limit 1"),
        [],
        gym_from_row,
    )
    .optional()
    .ok()
    .flatten()
}

pub fn create_gym(conn: &Connection, owner_id: &str, name: &str, slug: &str, city: Option<&str>) -> rusqlite::Result<String> {
    let id = uid();
    let ts = now();
    let theme = serde_json::to_string(&Theme::default()).unwrap_or_else(|_| "{}".into());
    conn.execute(
        "insert into gyms (id, owner_id, name, slug, city, theme, created_at, updated_at, dirty)
         values (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?7, 1)",
        params![id, owner_id, name, slug, city, theme, ts],
    )?;
    Ok(id)
}

pub fn update_gym(conn: &Connection, patch: &Value) -> Result<Gym, String> {
    // json key → (column, kind)
    let text_cols = [
        ("name", "name"),
        ("slug", "slug"),
        ("logoUrl", "logo_url"),
        ("phone", "phone"),
        ("address", "address"),
        ("city", "city"),
        ("country", "country"),
        ("timezone", "timezone"),
        ("currency", "currency"),
        ("openTime", "open_time"),
        ("closeTime", "close_time"),
        ("statusMode", "status_mode"),
        ("notice", "notice"),
    ];

    let mut sets: Vec<String> = Vec::new();
    let mut vals: Vec<rusqlite::types::Value> = Vec::new();

    for (key, col) in text_cols {
        if let Some(v) = patch.get(key) {
            sets.push(format!("{col} = ?"));
            if v.is_null() {
                vals.push(rusqlite::types::Value::Null);
            } else {
                vals.push(rusqlite::types::Value::Text(v.as_str().unwrap_or_default().to_string()));
            }
        }
    }

    if let Some(v) = patch.get("isOpen") {
        sets.push("is_open = ?".into());
        vals.push(rusqlite::types::Value::Integer(if v.as_bool().unwrap_or(false) { 1 } else { 0 }));
    }
    if let Some(v) = patch.get("portalEnabled") {
        sets.push("portal_enabled = ?".into());
        vals.push(rusqlite::types::Value::Integer(if v.as_bool().unwrap_or(true) { 1 } else { 0 }));
    }
    if let Some(v) = patch.get("openDays") {
        if let Some(arr) = v.as_array() {
            let joined = arr
                .iter()
                .filter_map(|x| x.as_i64())
                .map(|x| x.to_string())
                .collect::<Vec<_>>()
                .join(",");
            sets.push("open_days = ?".into());
            vals.push(rusqlite::types::Value::Text(joined));
        }
    }
    if let Some(v) = patch.get("theme") {
        sets.push("theme = ?".into());
        vals.push(rusqlite::types::Value::Text(v.to_string()));
    }

    if sets.is_empty() {
        return load_gym(conn).ok_or_else(|| "لا يوجد نادٍ محفوظ".to_string());
    }

    let ts = now();
    sets.push("updated_at = ?".into());
    vals.push(rusqlite::types::Value::Text(ts));
    sets.push("dirty = 1".into());

    let sql = format!("update gyms set {}", sets.join(", "));
    conn.execute(&sql, rusqlite::params_from_iter(vals))
        .map_err(|e| format!("تعذّر تحديث بيانات النادي: {e}"))?;

    load_gym(conn).ok_or_else(|| "لا يوجد نادٍ محفوظ".to_string())
}

pub fn seed_plans(conn: &Connection, gym_id: &str) -> rusqlite::Result<()> {
    let defaults: [(&str, i64, f64, &str, i64); 4] = [
        ("شهري", 30, 3000.0, "#10b981", 1),
        ("ثلاثة أشهر", 90, 8000.0, "#3b82f6", 2),
        ("سنوي", 365, 28000.0, "#8b5cf6", 3),
        ("يومي", 1, 300.0, "#f59e0b", 4),
    ];
    for (name, days, price, color, sort) in defaults {
        conn.execute(
            "insert into plans (id, gym_id, name, kind, duration_days, price, color, sort, created_at, updated_at, dirty)
             values (?1, ?2, ?3, 'time', ?4, ?5, ?6, ?7, ?8, ?8, 1)",
            params![uid(), gym_id, name, days, price, color, sort, now()],
        )?;
    }
    Ok(())
}

/* ──────────────────────────────────────────────────────────────── members ── */

const MEMBER_COLS: &str = "id, code, full_name, phone, email, gender, birth_date, photo_url, \
                           goal, notes, status, created_at";

fn member_from_row(r: &Row<'_>) -> rusqlite::Result<Member> {
    Ok(Member {
        id: r.get(0)?,
        code: r.get(1)?,
        full_name: r.get(2)?,
        phone: r.get(3)?,
        email: r.get(4)?,
        gender: r.get(5)?,
        birth_date: r.get(6)?,
        photo_url: r.get(7)?,
        goal: r.get(8)?,
        notes: r.get(9)?,
        status: r.get(10)?,
        created_at: r.get(11)?,
    })
}

pub fn list_members(conn: &Connection, gym_id: &str, q: &str) -> rusqlite::Result<Vec<Member>> {
    let term = format!("%{}%", q.trim());
    let mut stmt = conn.prepare(&format!(
        "select {MEMBER_COLS} from members
          where gym_id = ?1 and deleted_at is null and status <> 'archived'
            and (?2 = '%%' or full_name like ?2 or code like ?2 or phone like ?2)
          order by created_at desc"
    ))?;
    let rows = stmt.query_map(params![gym_id, term], member_from_row)?;
    rows.collect()
}

pub fn get_member(conn: &Connection, id: &str) -> Option<Member> {
    conn.query_row(
        &format!("select {MEMBER_COLS} from members where id = ?1"),
        [id],
        member_from_row,
    )
    .optional()
    .ok()
    .flatten()
}

fn next_code(conn: &Connection, gym_id: &str) -> String {
    let max: i64 = conn
        .query_row(
            "select coalesce(max(cast(replace(replace(code, 'M-', ''), 'm-', '') as integer)), 0)
               from members where gym_id = ?1",
            [gym_id],
            |r| r.get(0),
        )
        .unwrap_or(0);
    format!("M-{:03}", max + 1)
}

pub fn save_member(conn: &Connection, gym_id: &str, input: &MemberInput) -> Result<Member, String> {
    let ts = now();
    if let Some(id) = &input.id {
        conn.execute(
            "update members set full_name = ?1, phone = ?2, email = ?3, gender = ?4,
                    birth_date = ?5, goal = ?6, notes = ?7,
                    code = coalesce(?8, code), updated_at = ?9, dirty = 1
              where id = ?10 and gym_id = ?11",
            params![
                input.full_name.trim(), input.phone, input.email, input.gender,
                input.birth_date, input.goal, input.notes, input.code, ts, id, gym_id
            ],
        )
        .map_err(|e| format!("تعذّر تحديث العضو: {e}"))?;
        return get_member(conn, id).ok_or_else(|| "العضو غير موجود".to_string());
    }

    let id = uid();
    let code = input
        .code
        .clone()
        .filter(|c| !c.trim().is_empty())
        .unwrap_or_else(|| next_code(conn, gym_id));
    conn.execute(
        "insert into members (id, gym_id, code, full_name, phone, email, gender, birth_date,
                              goal, notes, status, created_at, updated_at, dirty)
         values (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, 'active', ?11, ?11, 1)",
        params![
            id, gym_id, code, input.full_name.trim(), input.phone, input.email,
            input.gender, input.birth_date, input.goal, input.notes, ts
        ],
    )
    .map_err(|e| format!("تعذّر إضافة العضو: {e}"))?;
    get_member(conn, &id).ok_or_else(|| "تعذّر إنشاء العضو".to_string())
}

pub fn delete_member(conn: &Connection, id: &str) -> rusqlite::Result<()> {
    let ts = now();
    conn.execute(
        "update members set deleted_at = ?1, updated_at = ?1, dirty = 1 where id = ?2",
        params![ts, id],
    )?;
    conn.execute(
        "update subscriptions set deleted_at = ?1, updated_at = ?1, dirty = 1 where member_id = ?2",
        params![ts, id],
    )?;
    Ok(())
}

/* ────────────────────────────────────────────────────────────────── plans ── */

const PLAN_COLS: &str = "id, name, kind, duration_days, sessions, price, description, color, active, sort";

fn plan_from_row(r: &Row<'_>) -> rusqlite::Result<Plan> {
    Ok(Plan {
        id: r.get(0)?,
        name: r.get(1)?,
        kind: r.get(2)?,
        duration_days: r.get(3)?,
        sessions: r.get(4)?,
        price: r.get(5)?,
        description: r.get(6)?,
        color: r.get(7)?,
        active: b(r.get(8)?),
        sort: r.get(9)?,
    })
}

pub fn list_plans(conn: &Connection, gym_id: &str) -> rusqlite::Result<Vec<Plan>> {
    let mut stmt = conn.prepare(&format!(
        "select {PLAN_COLS} from plans where gym_id = ?1 and deleted_at is null order by sort asc, price asc"
    ))?;
    let rows = stmt.query_map([gym_id], plan_from_row)?;
    rows.collect()
}

pub fn get_plan(conn: &Connection, id: &str) -> Option<Plan> {
    conn.query_row(&format!("select {PLAN_COLS} from plans where id = ?1"), [id], plan_from_row)
        .optional()
        .ok()
        .flatten()
}

pub fn save_plan(conn: &Connection, gym_id: &str, input: &PlanInput) -> Result<Plan, String> {
    let ts = now();
    if let Some(id) = &input.id {
        conn.execute(
            "update plans set name = ?1, kind = ?2, duration_days = ?3, sessions = ?4, price = ?5,
                    description = ?6, color = ?7, active = ?8, sort = ?9, updated_at = ?10, dirty = 1
              where id = ?11",
            params![
                input.name.trim(), input.kind.as_deref().unwrap_or("time"),
                input.duration_days.unwrap_or(30), input.sessions.unwrap_or(0),
                input.price.unwrap_or(0.0), input.description, input.color.as_deref().unwrap_or("#10b981"),
                if input.active.unwrap_or(true) { 1 } else { 0 }, input.sort.unwrap_or(0), ts, id
            ],
        )
        .map_err(|e| format!("تعذّر تحديث العرض: {e}"))?;
        return get_plan(conn, id).ok_or_else(|| "العرض غير موجود".to_string());
    }

    let id = uid();
    conn.execute(
        "insert into plans (id, gym_id, name, kind, duration_days, sessions, price, description, color, active, sort, created_at, updated_at, dirty)
         values (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?12, 1)",
        params![
            id, gym_id, input.name.trim(), input.kind.as_deref().unwrap_or("time"),
            input.duration_days.unwrap_or(30), input.sessions.unwrap_or(0), input.price.unwrap_or(0.0),
            input.description, input.color.as_deref().unwrap_or("#10b981"),
            if input.active.unwrap_or(true) { 1 } else { 0 }, input.sort.unwrap_or(99), ts
        ],
    )
    .map_err(|e| format!("تعذّر إنشاء العرض: {e}"))?;
    get_plan(conn, &id).ok_or_else(|| "تعذّر إنشاء العرض".to_string())
}

pub fn delete_plan(conn: &Connection, id: &str) -> rusqlite::Result<()> {
    let ts = now();
    conn.execute(
        "update plans set deleted_at = ?1, updated_at = ?1, dirty = 1 where id = ?2",
        params![ts, id],
    )?;
    Ok(())
}

/* ─────────────────────────────────────────────────────────── subscriptions ── */

const SUB_SELECT: &str = "select s.id, s.member_id, s.plan_id, s.plan_name, s.start_date, s.end_date,
        s.sessions_total, s.sessions_left, s.price, s.discount, s.paid_amount, s.status, s.notes,
        m.full_name
   from subscriptions s left join members m on m.id = s.member_id";

fn sub_from_row(r: &Row<'_>) -> rusqlite::Result<Subscription> {
    Ok(Subscription {
        id: r.get(0)?,
        member_id: r.get(1)?,
        plan_id: r.get(2)?,
        plan_name: r.get(3)?,
        start_date: r.get(4)?,
        end_date: r.get(5)?,
        sessions_total: r.get(6)?,
        sessions_left: r.get(7)?,
        price: r.get(8)?,
        discount: r.get(9)?,
        paid_amount: r.get(10)?,
        status: r.get(11)?,
        notes: r.get(12)?,
        member_name: r.get(13)?,
    })
}

pub fn list_subscriptions(conn: &Connection, gym_id: &str, status: Option<&str>) -> rusqlite::Result<Vec<Subscription>> {
    let sql = format!(
        "{SUB_SELECT} where s.gym_id = ?1 and s.deleted_at is null
           and (?2 is null or ?2 = 'all' or s.status = ?2)
         order by s.end_date desc"
    );
    let mut stmt = conn.prepare(&sql)?;
    let rows = stmt.query_map(params![gym_id, status], sub_from_row)?;
    rows.collect()
}

pub fn latest_subscription(conn: &Connection, member_id: &str) -> Option<Subscription> {
    conn.query_row(
        &format!(
            "{SUB_SELECT} where s.member_id = ?1 and s.deleted_at is null and s.status <> 'cancelled'
             order by s.end_date desc limit 1"
        ),
        [member_id],
        sub_from_row,
    )
    .optional()
    .ok()
    .flatten()
}

pub fn get_subscription(conn: &Connection, id: &str) -> Option<Subscription> {
    conn.query_row(&format!("{SUB_SELECT} where s.id = ?1"), [id], sub_from_row)
        .optional()
        .ok()
        .flatten()
}

pub fn create_subscription(conn: &Connection, gym_id: &str, input: &NewSubscriptionInput, actor: &str) -> Result<Subscription, String> {
    let member = get_member(conn, &input.member_id).ok_or_else(|| "العضو غير موجود".to_string())?;
    let plan = match &input.plan_id {
        Some(pid) => get_plan(conn, pid),
        None => list_plans(conn, gym_id)
            .map_err(|e| e.to_string())?
            .into_iter()
            .next(),
    };
    let (plan_id, plan_name, duration, sessions, plan_price) = match &plan {
        Some(p) => (
            Some(p.id.clone()),
            p.name.clone(),
            p.duration_days,
            p.sessions,
            p.price,
        ),
        None => (None, "اشتراك".to_string(), 30, 0, 0.0),
    };

    let start = input.start_date.clone().unwrap_or_else(today);
    let end = add_days(&start, duration);
    let price = input.price.unwrap_or(plan_price);
    let discount = input.discount.unwrap_or(0.0);
    let paid = (price - discount).max(0.0);
    let ts = now();
    let id = uid();

    // close out an older subscription that has already expired
    conn.execute(
        "update subscriptions set status = 'expired', updated_at = ?1, dirty = 1
          where member_id = ?2 and status = 'active' and end_date < ?3",
        params![ts, member.id, today()],
    )
    .ok();

    conn.execute(
        "insert into subscriptions (id, gym_id, member_id, plan_id, plan_name, start_date, end_date,
            sessions_total, sessions_left, price, discount, paid_amount, status, notes,
            created_at, updated_at, dirty)
         values (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, 'active', ?13, ?14, ?14, 1)",
        params![
            id, gym_id, member.id, plan_id, plan_name, start, end,
            sessions, sessions, price, discount, paid, input.note, ts
        ],
    )
    .map_err(|e| format!("تعذّر إنشاء الاشتراك: {e}"))?;

    if paid > 0.0 {
        conn.execute(
            "insert into payments (id, gym_id, member_id, subscription_id, amount, method, note, paid_at, created_by, created_at, updated_at, dirty)
             values (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?8, ?8, 1)",
            params![
                uid(), gym_id, member.id, id, paid,
                input.method.clone().unwrap_or_else(|| "cash".into()),
                input.note, ts, actor
            ],
        )
        .map_err(|e| format!("تعذّر تسجيل الدفعة: {e}"))?;
    }

    get_subscription(conn, &id).ok_or_else(|| "تعذّر إنشاء الاشتراك".to_string())
}

pub fn set_subscription_status(conn: &Connection, id: &str, status: &str) -> Result<Subscription, String> {
    conn.execute(
        "update subscriptions set status = ?1, updated_at = ?2, dirty = 1 where id = ?3",
        params![status, now(), id],
    )
    .map_err(|e| format!("تعذّر تحديث الاشتراك: {e}"))?;
    get_subscription(conn, id).ok_or_else(|| "الاشتراك غير موجود".to_string())
}

/* ─────────────────────────────────────────────────────────────── check-ins ── */

pub fn list_checkins(conn: &Connection, gym_id: &str, day: &str) -> rusqlite::Result<Vec<Checkin>> {
    let mut stmt = conn.prepare(
        "select c.id, c.member_id, c.at, c.source, m.full_name
           from checkins c left join members m on m.id = c.member_id
          where c.gym_id = ?1 and c.deleted_at is null and substr(c.at, 1, 10) = ?2
          order by c.at desc",
    )?;
    let rows = stmt.query_map(params![gym_id, day], |r| {
        Ok(Checkin {
            id: r.get(0)?,
            member_id: r.get(1)?,
            at: r.get(2)?,
            source: r.get(3)?,
            member_name: r.get(4)?,
        })
    })?;
    rows.collect()
}

pub fn member_checkins(conn: &Connection, member_id: &str, limit: i64) -> rusqlite::Result<Vec<Checkin>> {
    let mut stmt = conn.prepare(
        "select c.id, c.member_id, c.at, c.source, m.full_name
           from checkins c left join members m on m.id = c.member_id
          where c.member_id = ?1 and c.deleted_at is null
          order by c.at desc limit ?2",
    )?;
    let rows = stmt.query_map(params![member_id, limit], |r| {
        Ok(Checkin {
            id: r.get(0)?,
            member_id: r.get(1)?,
            at: r.get(2)?,
            source: r.get(3)?,
            member_name: r.get(4)?,
        })
    })?;
    rows.collect()
}

pub fn check_in(conn: &Connection, gym_id: &str, member_id: &str) -> Result<CheckinResult, String> {
    let member = get_member(conn, member_id).ok_or_else(|| "العضو غير موجود".to_string())?;
    let sub = latest_subscription(conn, member_id);

    let Some(sub) = sub else {
        return Ok(CheckinResult {
            ok: false,
            member: Some(member),
            subscription: None,
            reason: Some("no_subscription".into()),
            days_left: None,
        });
    };

    let left = days_left(&sub.end_date);
    if sub.status == "frozen" {
        return Ok(CheckinResult {
            ok: false,
            member: Some(member),
            subscription: Some(sub),
            reason: Some("frozen".into()),
            days_left: Some(left),
        });
    }
    if left < 0 {
        return Ok(CheckinResult {
            ok: false,
            member: Some(member),
            subscription: Some(sub),
            reason: Some("expired".into()),
            days_left: Some(left),
        });
    }

    let ts = now();
    let already: i64 = conn
        .query_row(
            "select count(*) from checkins where member_id = ?1 and substr(at, 1, 10) = ?2 and deleted_at is null",
            params![member_id, today()],
            |r| r.get(0),
        )
        .unwrap_or(0);

    conn.execute(
        "insert into checkins (id, gym_id, member_id, at, source, created_at, updated_at, dirty)
         values (?1, ?2, ?3, ?4, 'manual', ?4, ?4, 1)",
        params![uid(), gym_id, member_id, ts],
    )
    .map_err(|e| format!("تعذّر تسجيل الحضور: {e}"))?;

    Ok(CheckinResult {
        ok: true,
        member: Some(member),
        subscription: Some(sub),
        reason: if already > 0 { Some("already_today".into()) } else { None },
        days_left: Some(left),
    })
}

/* ──────────────────────────────────────────────────────────────── payments ── */

const PAY_SELECT: &str = "select p.id, p.member_id, p.subscription_id, p.amount, p.method, p.note,
        p.paid_at, p.created_by, m.full_name
   from payments p left join members m on m.id = p.member_id";

fn pay_from_row(r: &Row<'_>) -> rusqlite::Result<Payment> {
    Ok(Payment {
        id: r.get(0)?,
        member_id: r.get(1)?,
        subscription_id: r.get(2)?,
        amount: r.get(3)?,
        method: r.get(4)?,
        note: r.get(5)?,
        paid_at: r.get(6)?,
        created_by: r.get(7)?,
        member_name: r.get(8)?,
    })
}

pub fn list_payments(conn: &Connection, gym_id: &str, from: Option<&str>, to: Option<&str>) -> rusqlite::Result<Vec<Payment>> {
    let mut stmt = conn.prepare(&format!(
        "{PAY_SELECT} where p.gym_id = ?1 and p.deleted_at is null
           and (?2 is null or substr(p.paid_at, 1, 10) >= ?2)
           and (?3 is null or substr(p.paid_at, 1, 10) <= ?3)
         order by p.paid_at desc"
    ))?;
    let rows = stmt.query_map(params![gym_id, from, to], pay_from_row)?;
    rows.collect()
}

pub fn add_payment(conn: &Connection, gym_id: &str, input: &PaymentInput, actor: &str) -> Result<Payment, String> {
    if input.amount <= 0.0 {
        return Err("المبلغ يجب أن يكون أكبر من صفر".into());
    }
    let id = uid();
    let ts = now();
    conn.execute(
        "insert into payments (id, gym_id, member_id, subscription_id, amount, method, note, paid_at, created_by, created_at, updated_at, dirty)
         values (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?8, ?8, 1)",
        params![
            id, gym_id, input.member_id, input.subscription_id, input.amount,
            input.method, input.note, ts, actor
        ],
    )
    .map_err(|e| format!("تعذّر تسجيل الدفعة: {e}"))?;

    if let Some(sub_id) = &input.subscription_id {
        conn.execute(
            "update subscriptions set paid_amount = paid_amount + ?1, updated_at = ?2, dirty = 1 where id = ?3",
            params![input.amount, ts, sub_id],
        )
        .ok();
    }

    conn.query_row(&format!("{PAY_SELECT} where p.id = ?1"), [id], pay_from_row)
        .map_err(|e| format!("تعذّر قراءة الدفعة: {e}"))
}

/* ──────────────────────────────────────────────────────────────── expenses ── */

pub fn list_expenses(conn: &Connection, gym_id: &str) -> rusqlite::Result<Vec<Expense>> {
    let mut stmt = conn.prepare(
        "select id, title, category, amount, spent_at, note from expenses
          where gym_id = ?1 and deleted_at is null order by spent_at desc",
    )?;
    let rows = stmt.query_map([gym_id], |r| {
        Ok(Expense {
            id: r.get(0)?,
            title: r.get(1)?,
            category: r.get(2)?,
            amount: r.get(3)?,
            spent_at: r.get(4)?,
            note: r.get(5)?,
        })
    })?;
    rows.collect()
}

pub fn add_expense(conn: &Connection, gym_id: &str, input: &ExpenseInput) -> Result<Expense, String> {
    let id = uid();
    let ts = now();
    let spent = input.spent_at.clone().unwrap_or_else(today);
    conn.execute(
        "insert into expenses (id, gym_id, title, category, amount, spent_at, note, created_at, updated_at, dirty)
         values (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?8, 1)",
        params![
            id, gym_id, input.title.trim(),
            input.category.clone().unwrap_or_else(|| "general".into()),
            input.amount, spent, input.note, ts
        ],
    )
    .map_err(|e| format!("تعذّر تسجيل المصروف: {e}"))?;

    Ok(Expense {
        id,
        title: input.title.trim().to_string(),
        category: input.category.clone().unwrap_or_else(|| "general".into()),
        amount: input.amount,
        spent_at: spent,
        note: input.note.clone(),
    })
}

pub fn delete_expense(conn: &Connection, id: &str) -> rusqlite::Result<()> {
    conn.execute(
        "update expenses set deleted_at = ?1, updated_at = ?1, dirty = 1 where id = ?2",
        params![now(), id],
    )?;
    Ok(())
}

/* ─────────────────────────────────────────────────────────── announcements ── */

pub fn list_announcements(conn: &Connection, gym_id: &str) -> rusqlite::Result<Vec<Announcement>> {
    let mut stmt = conn.prepare(
        "select id, title, body, pinned, published, created_at from announcements
          where gym_id = ?1 and deleted_at is null order by pinned desc, created_at desc",
    )?;
    let rows = stmt.query_map([gym_id], |r| {
        Ok(Announcement {
            id: r.get(0)?,
            title: r.get(1)?,
            body: r.get(2)?,
            pinned: b(r.get(3)?),
            published: b(r.get(4)?),
            created_at: r.get(5)?,
        })
    })?;
    rows.collect()
}

pub fn save_announcement(conn: &Connection, gym_id: &str, input: &AnnouncementInput) -> Result<Announcement, String> {
    let ts = now();
    let id = input.id.clone().unwrap_or_else(uid);
    let pinned = if input.pinned.unwrap_or(false) { 1 } else { 0 };
    let published = if input.published.unwrap_or(true) { 1 } else { 0 };

    if input.id.is_some() {
        conn.execute(
            "update announcements set title = ?1, body = ?2, pinned = ?3, published = ?4,
                    updated_at = ?5, dirty = 1 where id = ?6",
            params![input.title.trim(), input.body, pinned, published, ts, id],
        )
        .map_err(|e| format!("تعذّر تحديث الإعلان: {e}"))?;
    } else {
        conn.execute(
            "insert into announcements (id, gym_id, title, body, pinned, published, created_at, updated_at, dirty)
             values (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?7, 1)",
            params![id, gym_id, input.title.trim(), input.body, pinned, published, ts],
        )
        .map_err(|e| format!("تعذّر إنشاء الإعلان: {e}"))?;
    }

    conn.query_row(
        "select id, title, body, pinned, published, created_at from announcements where id = ?1",
        [id],
        |r| {
            Ok(Announcement {
                id: r.get(0)?,
                title: r.get(1)?,
                body: r.get(2)?,
                pinned: b(r.get(3)?),
                published: b(r.get(4)?),
                created_at: r.get(5)?,
            })
        },
    )
    .map_err(|e| format!("تعذّر قراءة الإعلان: {e}"))
}

pub fn delete_announcement(conn: &Connection, id: &str) -> rusqlite::Result<()> {
    conn.execute(
        "update announcements set deleted_at = ?1, updated_at = ?1, dirty = 1 where id = ?2",
        params![now(), id],
    )?;
    Ok(())
}

/* ─────────────────────────────────────────────────────────────────── staff ── */

pub fn list_staff(conn: &Connection, gym_id: &str) -> rusqlite::Result<Vec<Staff>> {
    let mut stmt = conn.prepare(
        "select id, full_name, email, phone, role, active from staff
          where gym_id = ?1 and deleted_at is null order by role asc, full_name asc",
    )?;
    let rows = stmt.query_map([gym_id], |r| {
        Ok(Staff {
            id: r.get(0)?,
            full_name: r.get(1)?,
            email: r.get(2)?,
            phone: r.get(3)?,
            role: r.get(4)?,
            active: b(r.get(5)?),
        })
    })?;
    rows.collect()
}

pub fn save_staff(conn: &Connection, gym_id: &str, input: &StaffInput) -> Result<Staff, String> {
    let ts = now();
    let active = if input.active.unwrap_or(true) { 1 } else { 0 };
    let role = input.role.clone().unwrap_or_else(|| "receptionist".into());

    let saved_id = match &input.id {
        Some(id) => {
            conn.execute(
                "update staff set full_name = ?1, email = ?2, phone = ?3, role = ?4, active = ?5,
                        updated_at = ?6, dirty = 1 where id = ?7",
                params![input.full_name.trim(), input.email, input.phone, role, active, ts, id],
            )
            .map_err(|e| format!("تعذّر تحديث الموظف: {e}"))?;
            id.clone()
        }
        None => {
            let new_id = uid();
            conn.execute(
                "insert into staff (id, gym_id, full_name, email, phone, role, active, created_at, updated_at, dirty)
                 values (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?8, 1)",
                params![new_id, gym_id, input.full_name.trim(), input.email, input.phone, role, active, ts],
            )
            .map_err(|e| format!("تعذّر إضافة الموظف: {e}"))?;
            new_id
        }
    };

    Ok(Staff {
        id: saved_id,
        full_name: input.full_name.trim().to_string(),
        email: input.email.clone(),
        phone: input.phone.clone(),
        role,
        active: active == 1,
    })
}

pub fn delete_staff(conn: &Connection, id: &str) -> rusqlite::Result<()> {
    conn.execute(
        "update staff set deleted_at = ?1, updated_at = ?1, dirty = 1 where id = ?2",
        params![now(), id],
    )?;
    Ok(())
}

/* ─────────────────────────────────────────────────────────────────── stats ── */

const AR_MONTHS: [&str; 12] = [
    "جانفي", "فيفري", "مارس", "أفريل", "ماي", "جوان",
    "جويلية", "أوت", "سبتمبر", "أكتوبر", "نوفمبر", "ديسمبر",
];
const AR_DAYS: [&str; 7] = ["الاثنين", "الثلاثاء", "الأربعاء", "الخميس", "الجمعة", "السبت", "الأحد"];

pub fn stats(conn: &Connection, gym_id: &str) -> Result<Stats, String> {
    let today_s = today();
    let month_prefix = today_s[..7].to_string();
    let in_week = add_days(&today_s, 7);

    let count = |sql: &str, args: &[&dyn rusqlite::ToSql]| -> i64 {
        conn.query_row(sql, args, |r| r.get(0)).unwrap_or(0)
    };
    let money = |sql: &str, args: &[&dyn rusqlite::ToSql]| -> f64 {
        conn.query_row(sql, args, |r| r.get::<_, f64>(0)).unwrap_or(0.0)
    };

    let total_members = count(
        "select count(*) from members where gym_id = ?1 and deleted_at is null",
        &[&gym_id],
    );
    let active_members = count(
        "select count(distinct member_id) from subscriptions
          where gym_id = ?1 and deleted_at is null and status = 'active' and end_date >= ?2",
        &[&gym_id, &today_s],
    );
    let expiring7 = count(
        "select count(distinct member_id) from subscriptions
          where gym_id = ?1 and deleted_at is null and status = 'active'
            and end_date >= ?2 and end_date <= ?3",
        &[&gym_id, &today_s, &in_week],
    );
    let expired = count(
        "select count(distinct member_id) from subscriptions
          where gym_id = ?1 and deleted_at is null and end_date < ?2",
        &[&gym_id, &today_s],
    );
    let today_checkins = count(
        "select count(*) from checkins where gym_id = ?1 and deleted_at is null and substr(at,1,10) = ?2",
        &[&gym_id, &today_s],
    );
    let month_revenue = money(
        "select coalesce(sum(amount), 0) from payments
          where gym_id = ?1 and deleted_at is null and substr(paid_at,1,7) = ?2",
        &[&gym_id, &month_prefix],
    );
    let day_revenue = money(
        "select coalesce(sum(amount), 0) from payments
          where gym_id = ?1 and deleted_at is null and substr(paid_at,1,10) = ?2",
        &[&gym_id, &today_s],
    );
    let month_expenses = money(
        "select coalesce(sum(amount), 0) from expenses
          where gym_id = ?1 and deleted_at is null and substr(spent_at,1,7) = ?2",
        &[&gym_id, &month_prefix],
    );

    // revenue — last 6 months
    let mut revenue_series = Vec::new();
    let now_local = chrono::Local::now();
    let mut year = now_local.year();
    let mut month = now_local.month() as i32;
    let mut keys: Vec<(String, String)> = Vec::new();
    for _ in 0..6 {
        keys.push((format!("{:04}-{:02}", year, month), AR_MONTHS[(month - 1) as usize].to_string()));
        month -= 1;
        if month == 0 {
            month = 12;
            year -= 1;
        }
    }
    keys.reverse();
    for (key, label) in keys {
        let value = money(
            "select coalesce(sum(amount), 0) from payments
              where gym_id = ?1 and deleted_at is null and substr(paid_at,1,7) = ?2",
            &[&gym_id, &key],
        );
        revenue_series.push(SeriesPoint { label, value });
    }

    // attendance — last 7 days
    let mut attendance_series = Vec::new();
    for offset in (0..7).rev() {
        let date = add_days(&today_s, -offset);
        let label_idx = chrono::NaiveDate::parse_from_str(&date, "%Y-%m-%d")
            .map(|d| d.weekday().num_days_from_monday() as usize)
            .unwrap_or(0);
        let value = count(
            "select count(*) from checkins where gym_id = ?1 and deleted_at is null and substr(at,1,10) = ?2",
            &[&gym_id, &date],
        );
        attendance_series.push(SeriesPoint {
            label: AR_DAYS[label_idx].to_string(),
            value: value as f64,
        });
    }

    // members whose subscription expires within a week
    let mut expiring_list = Vec::new();
    {
        let mut stmt = conn
            .prepare(
                "select s.member_id, m.full_name, m.phone, s.end_date
                   from subscriptions s join members m on m.id = s.member_id
                  where s.gym_id = ?1 and s.deleted_at is null and s.status = 'active'
                    and s.end_date >= ?2 and s.end_date <= ?3
                  order by s.end_date asc limit 8",
            )
            .map_err(|e| e.to_string())?;
        let rows = stmt
            .query_map(params![gym_id, today_s, in_week], |r| {
                let end_date: String = r.get(3)?;
                Ok(ExpiringMember {
                    member_id: r.get(0)?,
                    member_name: r.get(1)?,
                    phone: r.get(2)?,
                    days_left: days_left(&end_date),
                    end_date,
                })
            })
            .map_err(|e| e.to_string())?;
        for row in rows {
            if let Ok(item) = row {
                expiring_list.push(item);
            }
        }
    }

    let recent_payments = list_payments(conn, gym_id, None, None)
        .map_err(|e| e.to_string())?
        .into_iter()
        .take(6)
        .collect();

    let mut plan_mix = Vec::new();
    for plan in list_plans(conn, gym_id).map_err(|e| e.to_string())? {
        let n: i64 = conn
            .query_row(
                "select count(*) from subscriptions
                  where plan_id = ?1 and deleted_at is null and status = 'active' and end_date >= ?2",
                params![plan.id, today_s],
                |r| r.get(0),
            )
            .unwrap_or(0);
        plan_mix.push(PlanSlice {
            name: plan.name,
            count: n,
            color: plan.color,
        });
    }

    Ok(Stats {
        total_members,
        active_members,
        expiring7,
        expired,
        today_checkins,
        month_revenue,
        day_revenue,
        month_expenses,
        revenue_series,
        attendance_series,
        expiring_list,
        recent_payments,
        plan_mix,
    })
}
