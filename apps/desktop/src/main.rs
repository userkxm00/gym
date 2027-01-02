// GymFlow desktop — application wiring (Slint UI <-> SQLite <-> Supabase sync).
//
// First launch: one-time owner setup (gym + email/password).
// Later launches: sign-in only (owner password or staff PIN).
// Recovery screen: reconnect Supabase and rebuild the local database.

// Windows GUI subsystem: without this the exe is built as a console app and
// double-clicking it opens a black console window next to the app window.
#![cfg_attr(windows, windows_subsystem = "windows")]

mod auth;
mod db;
mod i18n;
mod print;
mod sync;

use db::{BookingView, Db, MemberView, User};
use slint::{ComponentHandle, ModelRc, VecModel};
use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

slint::include_modules!();

#[derive(Clone)]
struct CartItem {
    id: String,
    name: String,
    price: f64,
    qty: i64,
}

struct AppState {
    db: Db,
    user: Option<User>,
    lang: i32, // 0 FR, 1 EN
    search: String,
    selected_member_id: String,
    cart: Vec<CartItem>,
    palette: Vec<PaletteItem>,
}

type Shared = Rc<RefCell<AppState>>;

fn models<T: Clone + 'static>(v: Vec<T>) -> ModelRc<T> {
    ModelRc::new(VecModel::from(v))
}

fn say(ui: &MainWindow, lang: i32, fr: &str, en: &str, ar: &str, es: &str, de: &str, error: bool) {
    ui.set_status_msg(i18n::pick(lang, fr, en, ar, es, de).into());
    ui.set_msg_error(error);
}
fn say_raw(ui: &MainWindow, msg: String, error: bool) {
    ui.set_status_msg(msg.into());
    ui.set_msg_error(error);
}
fn actor(st: &AppState) -> String {
    st.user
        .as_ref()
        .map(|u| if u.email.is_empty() { u.name.clone() } else { u.email.clone() })
        .unwrap_or_else(|| "unknown".to_string())
}
fn currency(st: &AppState) -> String {
    st.db.get_settings().currency
}
fn photos_dir() -> std::path::PathBuf {
    db::app_data_dir().join("photos")
}

fn photo_image(filename: &str) -> slint::Image {
    if filename.is_empty() {
        return Default::default();
    }
    let pp = photos_dir().join(filename);
    if pp.exists() {
        slint::Image::load_from_path(&pp).unwrap_or_default()
    } else {
        Default::default()
    }
}

fn url_encode(s: &str) -> String {
    let mut out = String::new();
    for b in s.bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => out.push(b as char),
            _ => out.push_str(&format!("%{b:02X}")),
        }
    }
    out
}

fn wa_digits(phone: &str) -> String {
    let d: String = phone.chars().filter(|c| c.is_ascii_digit()).collect();
    match d.strip_prefix('0') {
        Some(rest) => format!("213{rest}"),
        None => d,
    }
}

fn wa_atrisk_text(lang: i32, name: &str, plan: &str) -> String {
    let first = name.split_whitespace().next().unwrap_or(name);
    i18n::pick(
        lang,
        &format!("Salut {}, ça fait un moment qu'on ne t'a pas vu au club. Ta formule {} t'attend. Passe nous voir ou réponds ici pour renouveler !", first, plan),
        &format!("Hi {}, we haven't seen you at the gym for a while. Your {} plan is in place. Come see us or reply here to renew!", first, plan),
        &format!("مرحبًا {}، لم نرك منذ فترة في النادي. خطتك {} بانتظارك. مرّ علينا أو ردّ هنا للتجديد!", first, plan),
        &format!("Hola {}, hace tiempo que no te vemos en el gimnasio. Tu plan {} está en marcha. Ven a vernos o responde aquí para renovar!", first, plan),
        &format!("Hallo {}, wir haben dich schon länger nicht im Gym gesehen. Dein {}-Tarif läuft weiter. Komm vorbei oder antworte hier zur Verlängerung!", first, plan),
    )
    .to_string()
}

fn wa_link(phone: &str, text: &str) -> String {
    let d = wa_digits(phone);
    if d.is_empty() {
        return String::new();
    }
    if text.is_empty() {
        format!("https://wa.me/{d}")
    } else {
        format!("https://wa.me/{d}?text={}", url_encode(text))
    }
}

fn wa_expiring_text(lang: i32, name: &str, end: &str) -> String {
    i18n::pick(lang, &format!("Bonjour {name}, votre abonnement expire le {end}. Merci de le renouveler. — GymFlow"), &format!("Hello {name}, your subscription expires on {end}. Please renew it. — GymFlow"), &format!("مرحبًا {name}، ينتهي اشتراكك في {end}. يرجى تجديده. — GymFlow"), &format!("Hola {name}, tu suscripción vence el {end}. Por favor, renuévala. — GymFlow"), &format!("Hallo {name}, Ihr Abonnement läuft am {end} ab. Bitte erneuern Sie es. — GymFlow"))
}

fn wa_booking_text(lang: i32, b: &BookingView) -> String {
    if b.kind == "class" {
        i18n::pick(lang, &format!("Bonjour {}, votre réservation ({}) du {} est confirmée. — GymFlow", b.name, b.class_title, b.booking_date), &format!("Hello {}, your booking ({}) on {} is confirmed. — GymFlow", b.name, b.class_title, b.booking_date), &format!("مرحبًا {}، تم تأكيد حجزك ({}) بتاريخ {}. — GymFlow", b.name, b.class_title, b.booking_date), &format!("Hola {}, tu reserva ({}) para el {} está confirmada. — GymFlow", b.name, b.class_title, b.booking_date), &format!("Hallo {}, Ihre Buchung ({}) am {} ist bestätigt. — GymFlow", b.name, b.class_title, b.booking_date))
    } else {
        i18n::pick(lang, &format!("Bonjour {}, votre demande de séance d'essai est bien reçue. Nous vous contacterons bientôt. — GymFlow", b.name), &format!("Hello {}, your trial session request was received. We will contact you soon. — GymFlow", b.name), &format!("مرحبًا {}، تم استلام طلب الحصة التجريبية لك. سنتصل بك قريبًا. — GymFlow", b.name), &format!("Hola {}, hemos recibido tu solicitud de sesión de prueba. Te contactaremos pronto. — GymFlow", b.name), &format!("Hallo {}, Ihre Probestunde-Anfrage ist eingegangen. Wir melden uns bald bei Ihnen. — GymFlow", b.name))
    }
}

fn open_url(url: &str) {
    let _ = std::process::Command::new("cmd").args(["/C", "start", "", url]).spawn();
}

fn csv_cell(s: &str) -> String {
    format!("\"{}\"", s.replace('"', "\"\""))
}

fn write_csv_file(name: &str, header: &[&str], rows: Vec<Vec<String>>) -> Result<String, String> {
    let dir = db::app_data_dir().join("exports");
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let stamp = chrono::Local::now().format("%Y%m%d-%H%M%S");
    let path = dir.join(format!("{name}-{stamp}.csv"));
    let mut out = String::from("\u{feff}");
    out.push_str(&header.iter().map(|h| csv_cell(h)).collect::<Vec<_>>().join(";"));
    out.push('\n');
    for r in &rows {
        out.push_str(&r.iter().map(|c| csv_cell(c)).collect::<Vec<_>>().join(";"));
        out.push('\n');
    }
    std::fs::write(&path, out).map_err(|e| e.to_string())?;
    Ok(path.display().to_string())
}

fn maybe_auto_backup() {
    let db = match Db::open() {
        Ok(d) => d,
        Err(_) => return,
    };
    let today = db::today_str();
    if db.meta_get("last_auto_backup").as_deref() == Some(today.as_str()) {
        return;
    }
    let dir = db::app_data_dir().join("backups");
    if std::fs::create_dir_all(&dir).is_err() {
        return;
    }
    let stamp = chrono::Local::now().format("%Y%m%d-%H%M%S");
    let dest = dir.join(format!("auto-{stamp}.db"));
    if std::fs::copy(Db::db_path(), &dest).is_ok() {
        let _ = db.meta_set("last_auto_backup", &today);
        if let Ok(rd) = std::fs::read_dir(&dir) {
            let mut files: Vec<std::path::PathBuf> = rd
                .filter_map(|e| e.ok())
                .map(|e| e.path())
                .filter(|pp| pp.file_name().map(|n| n.to_string_lossy().starts_with("auto-")).unwrap_or(false))
                .collect();
            files.sort();
            while files.len() > 7 {
                let old = files.remove(0);
                let _ = std::fs::remove_file(old);
            }
        }
    }
}

fn fetch_latest_version() -> Option<String> {
    let client = reqwest::blocking::Client::builder()
        .timeout(std::time::Duration::from_secs(8))
        .build()
        .ok()?;
    let resp = client
        .get("https://api.github.com/repos/userkxm00/gym/releases/latest")
        .header("User-Agent", "GymFlow-Updater")
        .header("Accept", "application/vnd.github+json")
        .send()
        .ok()?;
    if !resp.status().is_success() {
        return None;
    }
    let v: serde_json::Value = resp.json().ok()?;
    let tag = v.get("tag_name")?.as_str()?;
    Some(tag.trim_start_matches('v').to_string())
}

/// Latest release version + Setup.exe download URL (for in-app updates).
fn fetch_latest_release() -> Option<(String, String)> {
    let client = reqwest::blocking::Client::builder()
        .timeout(std::time::Duration::from_secs(15))
        .build()
        .ok()?;
    let resp = client
        .get("https://api.github.com/repos/userkxm00/gym/releases/latest")
        .header("User-Agent", "GymFlow-Updater")
        .header("Accept", "application/vnd.github+json")
        .send()
        .ok()?;
    if !resp.status().is_success() {
        return None;
    }
    let v: serde_json::Value = resp.json().ok()?;
    let tag = v.get("tag_name")?.as_str()?.trim_start_matches('v').to_string();
    let assets = v.get("assets")?.as_array()?;
    for a in assets {
        if a.get("name").and_then(|n| n.as_str()) == Some("GymFlow-Setup.exe") {
            let url = a.get("browser_download_url")?.as_str()?.to_string();
            return Some((tag, url));
        }
    }
    None
}

fn update_path() -> std::path::PathBuf {
    std::env::temp_dir().join("GymFlow-Setup-update.exe")
}

fn download_file(url: &str, dest: &std::path::Path) -> Result<(), String> {
    let client = reqwest::blocking::Client::builder()
        .timeout(std::time::Duration::from_secs(300))
        .build()
        .map_err(|e| e.to_string())?;
    let mut resp = client.get(url).send().map_err(|e| e.to_string())?;
    if !resp.status().is_success() {
        return Err(format!("HTTP {}", resp.status()));
    }
    let mut f = std::fs::File::create(dest).map_err(|e| e.to_string())?;
    resp.copy_to(&mut f).map_err(|e| e.to_string())?;
    Ok(())
}

fn version_gt(a: &str, b: &str) -> bool {
    let pa: Vec<i64> = a.split('.').map(|x| x.trim().parse().unwrap_or(0)).collect();
    let pb: Vec<i64> = b.split('.').map(|x| x.trim().parse().unwrap_or(0)).collect();
    for i in 0..pa.len().max(pb.len()) {
        let x = pa.get(i).copied().unwrap_or(0);
        let y = pb.get(i).copied().unwrap_or(0);
        if x != y {
            return x > y;
        }
    }
    false
}

fn money(st: &AppState, v: f64) -> String {
    i18n::fmt_money(v, &currency(st))
}
fn parse_amount(s: &str) -> f64 {
    s.trim().replace(',', ".").parse::<f64>().unwrap_or(0.0)
}
fn parse_int(s: &str, def: i64) -> i64 {
    s.trim().parse::<i64>().unwrap_or(def)
}

/// Role permissions. owner = everything; manager = operations except
/// user administration, Supabase linking and backup restore; staff =
/// check-ins, payments and shop sales only.
/// Enforced in Rust on every sensitive callback (UI hiding is cosmetic only).
fn can(st: &AppState, perm: &str) -> bool {
    let role = st.user.as_ref().map(|u| u.role.as_str()).unwrap_or("");
    match role {
        "owner" => true,
        "manager" => matches!(
            perm,
            "manage_subs"
                | "record_payment"
                | "checkin"
                | "pos"
                | "pos_manage"
                | "manage_trainers"
                | "manage_expenses"
                | "announcements"
                | "settings"
        ),
        "staff" => matches!(perm, "record_payment" | "checkin" | "pos"),
        _ => false,
    }
}

fn require(ui: &MainWindow, st: &AppState, perm: &str) -> bool {
    if can(st, perm) {
        true
    } else {
        say(ui, st.lang, "Permission refusée pour votre rôle.", "Permission denied for your role.", "غير مسموح لدورك.", "Permiso denegado para tu rol.", "Keine Berechtigung für Ihre Rolle.", true);
        false
    }
}

fn try_sync(st: &AppState) -> Option<String> {
    let cfg = sync::load_cfg()?;
    if cfg.url.is_empty() || cfg.service_key.is_empty() {
        return None;
    }
    Some(sync::sync_now(&st.db, &cfg))
}

fn status_label(lang: i32, code: &str) -> String {
    match code {
        "active" => i18n::pick(lang, "Actif", "Active", "نشط", "Activo", "Aktiv"),
        "frozen" => i18n::pick(lang, "Gelé", "Frozen", "مجمّد", "Congelado", "Eingefroren"),
        "expired" => i18n::pick(lang, "Expiré", "Expired", "منتهٍ", "Vencido", "Abgelaufen"),
        _ => i18n::pick(lang, "Aucun abonnement", "No subscription", "لا اشتراك", "Sin suscripción", "Kein Abonnement"),
    }
}

fn fill_selection(ui: &MainWindow, st: &AppState) {
    if st.selected_member_id.is_empty() {
        ui.set_selected_member_name("".into());
        ui.set_sel_name("".into());
        ui.set_sel_branch("".into());
        ui.set_sel_phone("".into());
        ui.set_sel_code("".into());
        ui.set_sel_status("".into());
        ui.set_sel_plan("".into());
        ui.set_sel_end("".into());
        ui.set_sel_initial("".into());
        ui.set_sel_duration(0);
        ui.set_sel_days_left(-1);
        ui.set_sel_has_photo(false);
        ui.set_sel_photo(Default::default());
        ui.set_sel_sessions_left(-1);
        ui.set_sel_sessions_total(0);
        ui.set_sel_wa("".into());
        ui.set_body_items(models(Vec::<slint::SharedString>::new()));
        ui.set_workout_items(models(Vec::<slint::SharedString>::new()));
        return;
    }
    if let Ok(m) = st.db.member_view_by_id(&st.selected_member_id) {
        ui.set_selected_member_name(m.full_name.clone().into());
        ui.set_sel_name(m.full_name.clone().into());
        ui.set_sel_branch(m.branch_name.clone().into());
        ui.set_sel_phone(m.phone.clone().into());
        ui.set_sel_code(m.member_code.clone().into());
        ui.set_sel_status(status_label(st.lang, &m.status).into());
        ui.set_sel_plan(i18n::plan_name(st.lang, &m.plan_fr, &m.plan_en).into());
        ui.set_sel_end(m.end_date.clone().into());
        ui.set_sel_initial(m.full_name.chars().next().unwrap_or('-').to_uppercase().to_string().into());
        match st.db.latest_subscription_dates(&st.selected_member_id) {
            Some((sd, ed)) => {
                if let (Some(s), Some(e)) = (db::parse_date(&sd), db::parse_date(&ed)) {
                    ui.set_sel_duration((e - s).num_days() as i32);
                    ui.set_sel_days_left((e - db::today()).num_days() as i32);
                } else {
                    ui.set_sel_duration(0);
                    ui.set_sel_days_left(-1);
                }
            }
            None => {
                ui.set_sel_duration(0);
                ui.set_sel_days_left(-1);
            }
        }
        match st.db.sessions_remaining(&st.selected_member_id) {
            Some((left, total)) => {
                ui.set_sel_sessions_left(left as i32);
                ui.set_sel_sessions_total(total as i32);
            }
            None => {
                ui.set_sel_sessions_left(-1);
                ui.set_sel_sessions_total(0);
            }
        }
        ui.set_sel_has_photo(!m.photo_url.is_empty() && photos_dir().join(&m.photo_url).exists());
        ui.set_sel_photo(photo_image(&m.photo_url));
        ui.set_sel_wa(wa_link(&m.phone, &wa_expiring_text(st.lang, &m.full_name, &m.end_date)).into());
        let body_lines: Vec<slint::SharedString> = st
            .db
            .list_body_logs(&m.id)
            .iter()
            .map(|b| {
                if b.note.trim().is_empty() {
                    format!("{} · {:.1} kg", b.log_date, b.weight_kg).into()
                } else {
                    format!("{} · {:.1} kg · {}", b.log_date, b.weight_kg, b.note).into()
                }
            })
            .collect();
        ui.set_body_items(models(body_lines));
        let workout_lines: Vec<slint::SharedString> = st
            .db
            .list_workout_logs(&m.id)
            .iter()
            .map(|w| {
                if w.detail.trim().is_empty() {
                    format!("{} · {}", w.log_date, w.exercise).into()
                } else {
                    format!("{} · {} — {}", w.log_date, w.exercise, w.detail).into()
                }
            })
            .collect();
        ui.set_workout_items(models(workout_lines));
    }
}

/// Rebuild every list/stat model from the database. Settings form fields are
/// intentionally NOT touched here (that would clobber typing); see fill_settings.
fn refresh_all(ui: &MainWindow, st: &AppState) {
    let lang = st.lang;
    let db = &st.db;

    // localized combo models
    let plans = db.list_plans();
    ui.set_plans_model(models(
        plans
            .iter()
            .map(|p| i18n::plan_name(lang, &p.name_fr, &p.name_en).into())
            .collect::<Vec<slint::SharedString>>(),
    ));
    ui.set_plans_ids(models(
        plans.iter().map(|p| p.id.clone().into()).collect::<Vec<slint::SharedString>>(),
    ));
    ui.set_methods_model(models(
        if lang == 1 {
            vec!["Cash".into(), "Card".into(), "Transfer".into(), "Other".into()]
        } else {
            vec!["Cash".into(), "Carte".into(), "Virement".into(), "Autre".into()]
        },
    ));
    let trainers = db.list_trainers();
    let mut tnames: Vec<slint::SharedString> = vec!["—".into()];
    let mut tindex: HashMap<String, i32> = HashMap::new();
    for (i, t) in trainers.iter().enumerate() {
        tindex.insert(t.id.clone(), (i + 1) as i32);
        tnames.push(t.full_name.clone().into());
    }
    ui.set_trainers_names(models(tnames));
    ui.set_days_model(models(
        if lang == 1 {
            ["Monday", "Tuesday", "Wednesday", "Thursday", "Friday", "Saturday", "Sunday"]
        } else {
            ["Lundi", "Mardi", "Mercredi", "Jeudi", "Vendredi", "Samedi", "Dimanche"]
        }
        .iter()
        .map(|s| slint::SharedString::from(*s))
        .collect(),
    ));

    // users & roles combo (localized)
    ui.set_roles_model(models(
        if lang == 1 {
            vec!["Manager".into(), "Staff".into()]
        } else {
            vec!["Manager".into(), "Employé".into()]
        },
    ));
    ui.set_users(models(
        db.list_users()
            .iter()
            .map(|u| UserRow {
                id: u.id.clone().into(),
                name: u.name.clone().into(),
                email: u.email.clone().into(),
                role: u.role.clone().into(),
                active: u.active,
            })
            .collect(),
    ));

    // members
    ui.set_members(models(
        db.list_members(&st.search)
            .iter()
            .map(|m| MemberRow {
                id: m.id.clone().into(),
                name: m.full_name.clone().into(),
                phone: m.phone.clone().into(),
                code: m.member_code.clone().into(),
                status: m.status.clone().into(),
                plan: i18n::plan_name(lang, &m.plan_fr, &m.plan_en).into(),
                end_date: m.end_date.clone().into(),
                days: m.days_remaining as i32,
                initial: m.full_name.chars().next().unwrap_or('-').to_uppercase().to_string().into(),
                photo: photo_image(&m.photo_url),
                has_photo: !m.photo_url.is_empty() && photos_dir().join(&m.photo_url).exists(),
            })
            .collect(),
    ));

    // subscriptions
    ui.set_subs(models(
        db.list_subscriptions()
            .iter()
            .map(|s| SubRow {
                id: s.id.clone().into(),
                member: s.member_name.clone().into(),
                plan: i18n::plan_name(lang, &s.plan_fr, &s.plan_en).into(),
                end_date: s.end_date.clone().into(),
                status: s.status.clone().into(),
                days: s.days_remaining as i32,
            })
            .collect(),
    ));

    // payments
    ui.set_payments(models(
        db.list_payments()
            .iter()
            .map(|p| PaymentRow {
                date: p.date.clone().into(),
                member: p.member_name.clone().into(),
                amount: money(st, p.amount).into(),
                method: p.method.clone().into(),
                receipt: p.receipt_no.clone().into(),
            })
            .collect(),
    ));

    // attendance (today)
    ui.set_attendance(models(
        db.today_attendance()
            .iter()
            .map(|a| AttendanceRow {
                member: a.member_name.clone().into(),
                time: a.time.clone().into(),
                method: a.method.clone().into(),
            })
            .collect(),
    ));

    // trainers & classes
    ui.set_trainers(models(
        trainers
            .iter()
            .map(|t| TrainerRow {
                id: t.id.clone().into(),
                name: t.full_name.clone().into(),
                specialty: i18n::pick(lang, &t.specialty_fr, &t.specialty_en, "", "", "").into(),
            })
            .collect(),
    ));
    ui.set_classes(models(
        db.list_classes()
            .iter()
            .map(|c| ClassRow {
                id: c.id.clone().into(),
                title: i18n::pick(lang, &c.title_fr, &c.title_en, "", "", "").into(),
                trainer: c.trainer_name.clone().into(),
                day: c.day_of_week as i32,
                hours: format!("{}–{}", c.start_time.get(..5).unwrap_or(&c.start_time), c.end_time.get(..5).unwrap_or(&c.end_time)).into(),
            })
            .collect(),
    ));

    // products
    ui.set_products(models(
        db.list_products()
            .iter()
            .map(|p| ProductRow {
                id: p.id.clone().into(),
                name: p.name.clone().into(),
                price: money(st, p.price).into(),
                stock: p.stock as i32,
            })
            .collect(),
    ));

    // cart
    let mut cart_total = 0.0f64;
    ui.set_cart(models(
        st.cart
            .iter()
            .map(|c| {
                cart_total += c.price * c.qty as f64;
                CartRow {
                    id: c.id.clone().into(),
                    name: c.name.clone().into(),
                    qty: c.qty as i32,
                    line: money(st, c.price * c.qty as f64).into(),
                }
            })
            .collect(),
    ));
    ui.set_cart_total(money(st, cart_total).into());

    // expenses
    ui.set_expenses(models(
        db.list_expenses()
            .iter()
            .map(|e| ExpenseRow {
                title: e.title.clone().into(),
                category: e.category.clone().into(),
                amount: money(st, e.amount).into(),
                date: e.spent_at.clone().into(),
            })
            .collect(),
    ));

    // announcements
    ui.set_announcements(models(
        db.list_announcements()
            .iter()
            .map(|a| AnnouncementRow {
                id: a.id.clone().into(),
                title: i18n::pick(lang, &a.title_fr, &a.title_en, "", "", "").into(),
                body: i18n::pick(lang, &a.body_fr, &a.body_en, "", "", "").into(),
                published: a.is_published,
            })
            .collect(),
    ));

    // dashboard stats + chart
    let stats = db.stats();
    ui.set_stat_revenue(money(st, stats.revenue_today).into());
    ui.set_stat_sales(money(st, stats.sales_today).into());
    ui.set_stat_active(stats.active_members.to_string().into());
    ui.set_stat_expiring(stats.expiring_today.to_string().into());
    ui.set_stat_checkins(stats.checkins_today.to_string().into());
    ui.set_stat_revenue_num(stats.revenue_today as f32);
    ui.set_stat_active_num(stats.active_members as i32);
    ui.set_stat_expiring_num(stats.expiring_today as i32);
    ui.set_stat_checkins_num(stats.checkins_today as i32);
    ui.set_currency_code(currency(st).into());
    let chart32: Vec<f32> = stats.chart.iter().map(|v| *v as f32).collect();
    ui.set_chart_max(chart32.iter().cloned().fold(0.0f32, f32::max));
    ui.set_chart_values(models(chart32));

    // expiring soon
    let exp: Vec<MiniRow> = db
        .expiring_soon()
        .iter()
        .map(|m: &MemberView| MiniRow {
            name: m.full_name.clone().into(),
            info: format!(
                "{} · {}",
                i18n::plan_name(lang, &m.plan_fr, &m.plan_en),
                m.end_date
            )
            .into(),
            days: m.days_remaining as i32,
            wa: wa_link(&m.phone, &wa_expiring_text(lang, &m.full_name, &m.end_date)).into(),
        })
        .collect();
    ui.set_expiring(models(exp));

    // v1.6: low stock, audit, bookings, reports
    let low: Vec<MiniRow> = db
        .low_stock_products(3)
        .iter()
        .map(|(_id, name, stock)| MiniRow {
            name: name.clone().into(),
            info: stock.to_string().into(),
            days: *stock as i32,
            wa: "".into(),
        })
        .collect();
    ui.set_low_stock(models(low));

    let audit: Vec<AuditRow> = db
        .latest_audit(120)
        .iter()
        .map(|a| AuditRow {
            actor: a.actor.clone().into(),
            action: a.action.clone().into(),
            entity: a.entity.clone().into(),
            at: a.at.clone().into(),
        })
        .collect();
    ui.set_audit_items(models(audit));

    let bookings: Vec<BookingRow> = db
        .list_bookings()
        .iter()
        .map(|b| BookingRow {
            id: b.id.clone().into(),
            kind: b.kind.clone().into(),
            name: b.name.clone().into(),
            phone: b.phone.clone().into(),
            class_title: b.class_title.clone().into(),
            date: b.booking_date.clone().into(),
            message: b.message.clone().into(),
            status: b.status.clone().into(),
            created: b.created_at.clone().into(),
            wa: wa_link(&b.phone, &wa_booking_text(lang, b)).into(),
        })
        .collect();
    ui.set_bookings_items(models(bookings));

    let plan_list0 = db.list_plans();
    let plan_name_of = |pid: &str| -> String {
        if pid.trim().is_empty() {
            i18n::pick(lang, "Toutes les formules", "All plans", "كل الخطط", "Todos los planes", "Alle Tarife").to_string()
        } else {
            plan_list0
                .iter()
                .find(|pl| pl.id == pid)
                .map(|pl| i18n::pick(lang, &pl.name_fr, &pl.name_en, &pl.name_en, &pl.name_en, &pl.name_en).to_string())
                .unwrap_or_else(|| pid.to_string())
        }
    };
    let programs: Vec<ProgramRow> = db
        .list_programs()
        .iter()
        .map(|p| ProgramRow {
            id: p.id.clone().into(),
            title: i18n::pick(lang, &p.title_fr, &p.title_en, &p.title_en, &p.title_en, &p.title_en).into(),
            plan: plan_name_of(&p.plan_id).into(),
        })
        .collect();
    ui.set_programs_items(models(programs));
    let mut pr_plans: Vec<slint::SharedString> = vec![i18n::pick(lang, "Toutes les formules", "All plans", "كل الخطط", "Todos los planes", "Alle Tarife").into()];
    let plan_list = db.list_plans();
    for pl in &plan_list {
        pr_plans.push(i18n::pick(lang, &pl.name_fr, &pl.name_en, &pl.name_en, &pl.name_en, &pl.name_en).into());
    }
    ui.set_pr_plans(models(pr_plans));

    let atrisk: Vec<AtRiskRow> = db
        .at_risk_members()
        .iter()
        .map(|a| {
            let plan_name = i18n::pick(lang, &a.plan_fr, &a.plan_en, &a.plan_en, &a.plan_en, &a.plan_en);
            let sub = format!("{} · {}", plan_name, a.end_date);
            AtRiskRow {
                id: a.id.clone().into(),
                name: a.name.clone().into(),
                sub: sub.into(),
                wa: wa_link(&a.phone, &wa_atrisk_text(lang, &a.name, &plan_name)).into(),
            }
        })
        .collect();
    ui.set_atrisk_items(models(atrisk));
    ui.set_bookings_new(db.new_bookings_count() as i32);

    let rev = db.revenue_by_month(6);
    ui.set_rep_max(rev.iter().map(|(_, v)| *v as f32).fold(0.0f32, f32::max));
    ui.set_rep_values(models(rev.iter().map(|(_, v)| *v as f32).collect::<Vec<f32>>()));
    ui.set_rep_labels(models(
        rev.iter().map(|(k, _)| slint::SharedString::from(k.as_str())).collect::<Vec<slint::SharedString>>(),
    ));

    let tops: Vec<TopRow> = db
        .top_products(5)
        .iter()
        .map(|(n, q, amt)| TopRow {
            name: n.clone().into(),
            val: q.to_string().into(),
            sub: money(st, *amt).into(),
        })
        .collect();
    ui.set_top_products(models(tops));

    let brevs: Vec<TopRow> = db
        .revenue_by_branch()
        .into_iter()
        .map(|(name, amt)| TopRow {
            name: if name.is_empty() {
                i18n::pick(lang, "(Sans succursale)", "(No branch)", "(بلا فرع)", "(Sin sucursal)", "(Kein Standort)").into()
            } else {
                name.into()
            },
            val: money(st, amt).into(),
            sub: "".into(),
        })
        .collect();
    ui.set_branch_revs(models(brevs));

    let tplans: Vec<TopRow> = db
        .top_plans(5)
        .iter()
        .map(|(fr, en, c)| TopRow {
            name: i18n::plan_name(lang, fr, en).into(),
            val: c.to_string().into(),
            sub: "".into(),
        })
        .collect();
    ui.set_top_plans(models(tplans));

    let tstaff: Vec<TopRow> = db
        .staff_sales(5)
        .iter()
        .map(|(email, total)| TopRow {
            name: email.clone().into(),
            val: money(st, *total).into(),
            sub: "".into(),
        })
        .collect();
    ui.set_top_staff(models(tstaff));

    apply_open_status(ui, st);
    fill_selection(ui, st);
}

fn parse_hex(hex: &str) -> Option<(u8, u8, u8)> {
    let h = hex.trim().trim_start_matches('#');
    if h.len() != 6 {
        return None;
    }
    let v = u32::from_str_radix(h, 16).ok()?;
    Some(((v >> 16) as u8, ((v >> 8) & 0xff) as u8, (v & 0xff) as u8))
}

/// Push the gym's accent color (Settings) into the UI: base, deep shade and
/// light tint are derived here so Slint only interpolates solid colors.
fn apply_theme(ui: &MainWindow, hex: &str) {
    let (r, g, b) = parse_hex(hex).unwrap_or((14, 165, 233));
    let shade = |f: f64| {
        slint::Color::from_rgb_u8(
            (r as f64 * f) as u8,
            (g as f64 * f) as u8,
            (b as f64 * f) as u8,
        )
    };
    let tint = |f: f64| {
        slint::Color::from_rgb_u8(
            r + ((255 - r) as f64 * f) as u8,
            g + ((255 - g) as f64 * f) as u8,
            b + ((255 - b) as f64 * f) as u8,
        )
    };
    ui.set_accent(slint::Color::from_rgb_u8(r, g, b));
    ui.set_accent_deep(shade(0.52));
    ui.set_accent_light(tint(0.45));
}

fn apply_open_status(ui: &MainWindow, st: &AppState) {
    let s = st.db.get_settings();
    ui.set_is_open_effective(Db::effective_is_open(&s));
    ui.set_open_hours(format!("{} – {}", s.opens_at, s.closes_at).into());
    ui.set_gym_name(s.name.clone().into());
    apply_theme(ui, &s.primary_color);
}

fn fill_settings(ui: &MainWindow, st: &AppState) {
    let s = st.db.get_settings();
    ui.set_s_name(s.name.clone().into());
    ui.set_s_phone(s.phone.clone().into());
    ui.set_s_whatsapp(s.whatsapp.clone().into());
    ui.set_s_address(s.address.clone().into());
    ui.set_s_opens(s.opens_at.clone().into());
    ui.set_s_closes(s.closes_at.clone().into());
    ui.set_s_currency(s.currency.clone().into());
    ui.set_s_payment_link(s.payment_link.clone().into());
    ui.set_s_cooldown(s.checkin_cooldown_minutes.to_string().into());
    ui.set_crash_optin(st.db.meta_get("crash_reporting").as_deref() == Some("1"));
    let brows: Vec<BranchRow> = st.db.list_branches().into_iter().map(|b| BranchRow {
        id: b.id.clone().into(),
        name: b.name.clone().into(),
        city: b.city.clone().into(),
        main: b.is_main,
        active: b.active,
    }).collect();
    ui.set_branches_list(models(brows));
    ui.set_s_color(s.primary_color.clone().into());
    ui.set_s_instagram(s.instagram.clone().into());
    ui.set_s_facebook(s.facebook.clone().into());
    ui.set_s_maps(s.google_maps_url.clone().into());
    ui.set_s_language(if s.language == "en" { 1 } else if s.language == "ar" { 2 } else if s.language == "es" { 3 } else if s.language == "de" { 4 } else { 0 });
    if let Some(cfg) = sync::load_cfg() {
        ui.set_sb_url(cfg.url.clone().into());
        ui.set_sb_service(cfg.service_key.clone().into());
        ui.set_sb_anon(cfg.anon_key.clone().into());
    }
}

fn after_login(ui: &MainWindow, st: &AppState) {
    let (name, role_label) = match &st.user {
        Some(u) => {
            let n = if u.name.is_empty() { u.email.clone() } else { u.name.clone() };
            let r = if u.role == "owner" {
                i18n::pick(st.lang, "Propriétaire", "Owner", "مالك", "Propietario", "Inhaber")
            } else {
                i18n::pick(st.lang, "Employé", "Staff", "موظف", "Personal", "Personal")
            };
            (n, r)
        }
        None => (String::new(), String::new()),
    };
    ui.set_logged_in(true);
    ui.set_setup_needed(false);
    ui.set_recovery_mode(false);
    ui.set_user_initial(name.chars().next().unwrap_or('G').to_uppercase().to_string().into());
    ui.set_user_name(name.into());
    ui.set_user_role(role_label.into());
    ui.set_user_role_code(st.user.as_ref().map(|u| u.role.clone()).unwrap_or_default().into());
    ui.set_compact_mode(st.db.meta_get("compact_mode").as_deref() == Some("1"));
    ui.set_page(0);
    fill_settings(ui, st);
    refresh_all(ui, st);
    if let Some(res) = try_sync(st) {
        let _ = res;
        refresh_all(ui, st);
    }
}

fn build_palette(st: &AppState, query: &str) -> Vec<PaletteItem> {
    let pick = |f: &str, en: &str| if st.lang == 1 { en.to_string() } else { f.to_string() };
    let role = st.user.as_ref().map(|u| u.role.as_str()).unwrap_or("");
    let staff = role == "staff";
    let can_settings = role == "owner" || role == "manager";
    let mut all: Vec<PaletteItem> = Vec::new();
    let mut pg = |f: &str, e: &str, hint: &str, p: i32, icon: &str, all: &mut Vec<PaletteItem>| {
        all.push(PaletteItem { title: pick(f, e).into(), hint: hint.into(), page: p, act: 0, icon: icon.into() });
    };
    pg("Tableau de bord", "Dashboard", "Ctrl+1", 0, "icons/home.svg", &mut all);
    pg("Membres", "Members", "Ctrl+2", 1, "icons/users.svg", &mut all);
    pg("Abonnements", "Subscriptions", "Ctrl+3", 2, "icons/calendar-check.svg", &mut all);
    pg("Paiements", "Payments", "Ctrl+4", 3, "icons/credit-card.svg", &mut all);
    pg("Présences", "Attendance", "Ctrl+5", 4, "icons/clock.svg", &mut all);
    if !staff {
        pg("Coachs & cours", "Coaches & classes", "Ctrl+6", 5, "icons/dumbbell.svg", &mut all);
    }
    pg("Boutique", "Shop", "Ctrl+7", 6, "icons/cart.svg", &mut all);
    if !staff {
        pg("Dépenses", "Expenses", "Ctrl+8", 7, "icons/wallet.svg", &mut all);
        pg("Annonces", "Announcements", "Ctrl+9", 8, "icons/megaphone.svg", &mut all);
    }
    if can_settings {
        pg("Paramètres", "Settings", "Ctrl+0", 9, "icons/settings.svg", &mut all);
    }
    pg("Nouveau membre", "New member", "", 1, "icons/plus.svg", &mut all);
    pg("Enregistrer une présence", "Check in a member", "", 4, "icons/qr.svg", &mut all);
    if !staff {
        pg("Rapports", "Reports", "", 10, "icons/chart.svg", &mut all);
    }
    if role == "owner" {
        pg("Journal d'audit", "Audit log", "", 11, "icons/shield.svg", &mut all);
    }
    pg("Réservations", "Bookings", "", 12, "icons/inbox.svg", &mut all);
    all.push(PaletteItem { title: pick("Actualiser", "Refresh").into(), hint: "".into(), page: -1, act: 1, icon: "icons/download.svg".into() });
    all.push(PaletteItem { title: pick("Synchroniser Supabase", "Sync Supabase").into(), hint: "".into(), page: -1, act: 2, icon: "icons/cloud.svg".into() });
    if can_settings {
        let open_now = Db::effective_is_open(&st.db.get_settings());
        all.push(PaletteItem {
            title: pick(
                if open_now { "Marquer fermé" } else { "Marquer ouvert" },
                if open_now { "Mark closed" } else { "Mark open" },
            ).into(),
            hint: "".into(),
            page: -1,
            act: 3,
            icon: "icons/clock.svg".into(),
        });
    }
    let q = query.trim().to_lowercase();
    if q.is_empty() {
        return all;
    }
    all.into_iter().filter(|it| it.title.to_lowercase().contains(q.as_str())).collect()
}

fn palette_go(stc: &Shared, ui: &MainWindow, page: i32, act: i32) {
    ui.set_palette_open(false);
    ui.set_palette_query("".into());
    ui.set_palette_sel(0);
    ui.set_palette_items(models(Vec::new()));
    stc.borrow_mut().palette.clear();
    match act {
        1 => {
            let st = stc.borrow();
            refresh_all(ui, &st);
        }
        2 => {
            let st = stc.borrow();
            match sync::load_cfg() {
                Some(cfg) if !cfg.url.is_empty() && !cfg.service_key.is_empty() => {
                    let res = sync::sync_now(&st.db, &cfg);
                    refresh_all(ui, &st);
                    say_raw(ui, format!("{} ({})", i18n::pick(st.lang, "Synchronisation terminée.", "Sync complete.", "اكتملت المزامنة.", "Sincronización completada.", "Synchronisierung abgeschlossen."), res), false);
                }
                _ => say(ui, st.lang, "Supabase n'est pas lié. Ouvrez Paramètres pour le connecter.", "Supabase is not linked. Open Settings to connect it.", "Supabase غير مربوط. افتح الإعدادات لربطه.", "Supabase no está vinculado. Abre Ajustes para conectarlo.", "Supabase ist nicht verbunden. Öffnen Sie die Einstellungen, um es zu verbinden.", true),
            }
        }
        3 => {
            let st = stc.borrow();
            if !require(ui, &st, "settings") {
                return;
            }
            let cur = Db::effective_is_open(&st.db.get_settings());
            let mut s = st.db.get_settings();
            s.is_open = !cur;
            s.open_mode = "manual".into();
            s.updated_by_email = actor(&st);
            match st.db.save_settings(&s) {
                Ok(()) => {
                    let synced = try_sync(&st);
                    refresh_all(ui, &st);
                    let base = if !cur {
                        i18n::pick(st.lang, "Salle marquée OUVERTE — le site est à jour.", "Gym marked OPEN — website updated.", "تم تعليم القاعة كمفتوحة — تم تحديث الموقع.", "Gimnasio marcado como ABIERTO — web actualizada.", "Studio als GEÖFFNET markiert — Website aktualisiert.")
                    } else {
                        i18n::pick(st.lang, "Salle marquée FERMÉE — le site est à jour.", "Gym marked CLOSED — website updated.", "تم تعليم القاعة كمغلقة — تم تحديث الموقع.", "Gimnasio marcado como CERRADO — web actualizada.", "Studio als GESCHLOSSEN markiert — Website aktualisiert.")
                    };
                    match synced {
                        Some(r) => say_raw(ui, format!("{base} ({r})"), false),
                        None => say_raw(ui, base, false),
                    }
                }
                Err(e) => say_raw(ui, e, true),
            }
        }
        _ => ui.set_page(page),
    }
}


/// Install a panic hook that appends every crash to
/// %LOCALAPPDATA%/GymFlow/crash.log so failures are diagnosable instead of silent.
fn install_crash_hook() {
    std::panic::set_hook(Box::new(|info| {
        let payload = if let Some(s) = info.payload().downcast_ref::<&str>() {
            s.to_string()
        } else if let Some(s) = info.payload().downcast_ref::<String>() {
            s.clone()
        } else {
            "unknown panic".to_string()
        };
        let loc = info
            .location()
            .map(|l| format!("({}:{})", l.file(), l.line()))
            .unwrap_or_default();
        let line = format!("{} PANIC: {} {}\n", db::now_iso(), payload, loc);
        if let Ok(mut f) = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(db::app_data_dir().join("crash.log"))
        {
            use std::io::Write;
            let _ = f.write_all(line.as_bytes());
        }
    }));
}


// -- gym pairing QR (member app) -------------------------------------------------
// Same GYMFLOW1: payload the member app scans (apps/member/src/lib/pairing.ts):
// base64url(JSON {u,k}) of the gym's Supabase URL + anon key. The owner
// generates it here, saves/prints the PNG and displays it at reception;
// members scan it once in the app to link their phone to this gym.

fn b64url_encode(data: &[u8]) -> String {
    const TABLE: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_";
    let mut out = String::with_capacity((data.len() + 2) / 3 * 4);
    for chunk in data.chunks(3) {
        let b0 = chunk[0] as u32;
        let b1 = *chunk.get(1).unwrap_or(&0) as u32;
        let b2 = *chunk.get(2).unwrap_or(&0) as u32;
        let n = (b0 << 16) | (b1 << 8) | b2;
        out.push(TABLE[(n >> 18) as usize & 63] as char);
        out.push(TABLE[(n >> 12) as usize & 63] as char);
        if chunk.len() > 1 {
            out.push(TABLE[(n >> 6) as usize & 63] as char);
        }
        if chunk.len() > 2 {
            out.push(TABLE[n as usize & 63] as char);
        }
    }
    out
}

// MUST MATCH the member app (apps/member/src/lib/pairing.ts PAIRING_SECRET).
const PAIRING_SECRET: &str = "gymflow-pairing-v2-secret-9f27c1";

fn encrypt_gym_pairing(
    url: &str,
    anon: &str,
    name: &str,
    phone: &str,
    whatsapp: &str,
    facebook: &str,
    instagram: &str,
    maps: &str,
) -> Option<String> {
    use aes_gcm::aead::{Aead, KeyInit, OsRng};
    use aes_gcm::aead::rand_core::RngCore;
    use sha2::Digest;
    let mut obj = serde_json::Map::new();
    obj.insert("u".to_string(), serde_json::Value::String(url.trim().to_string()));
    obj.insert("k".to_string(), serde_json::Value::String(anon.trim().to_string()));
    for (key, val) in [
        ("n", name),
        ("p", phone),
        ("w", whatsapp),
        ("f", facebook),
        ("i", instagram),
        ("m", maps),
    ] {
        let v = val.trim();
        if !v.is_empty() {
            obj.insert(key.to_string(), serde_json::Value::String(v.to_string()));
        }
    }
    let json = serde_json::Value::Object(obj).to_string();
    let mut hasher = sha2::Sha256::new();
    hasher.update(PAIRING_SECRET.as_bytes());
    let key = hasher.finalize();
    let cipher = aes_gcm::Aes256Gcm::new(aes_gcm::Key::<aes_gcm::Aes256Gcm>::from_slice(&key));
    let mut iv = [0u8; 12];
    OsRng.fill_bytes(&mut iv);
    let ct = cipher
        .encrypt(aes_gcm::Nonce::from_slice(&iv), json.as_bytes())
        .ok()?;
    let mut bytes = iv.to_vec();
    bytes.extend_from_slice(&ct);
    Some(format!("GYMFLOW2:{}", b64url_encode(&bytes)))
}

fn gym_payload_from_fields(
    url: &str,
    anon: &str,
    name: &str,
    phone: &str,
    whatsapp: &str,
    facebook: &str,
    instagram: &str,
    maps: &str,
    slot: &Rc<RefCell<Option<String>>>,
) -> Option<String> {
    if url.trim().is_empty() || anon.trim().is_empty() {
        return None;
    }
    let payload = encrypt_gym_pairing(url, anon, name, phone, whatsapp, facebook, instagram, maps)?;
    *slot.borrow_mut() = Some(payload.clone());
    Some(payload)
}

fn render_gym_qr(payload: &str) -> Option<slint::Image> {
    // Save the PNG first, then let Slint decode it for display — avoids
    // fighting SharedPixelBuffer's pixel-type API across Slint versions.
    let path = save_gym_qr_png(payload)?;
    slint::Image::load_from_path(&path).ok()
}

fn save_gym_qr_png(payload: &str) -> Option<std::path::PathBuf> {
    let code = qrcode::QrCode::new(payload.as_bytes()).ok()?;
    let img = code
        .render::<image::Luma<u8>>()
        .min_dimensions(1024, 1024)
        .build();
    let path = db::app_data_dir().join("gym-qr.png");
    img.save(&path).ok()?;
    Some(path)
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    install_crash_hook();
    // Single-instance guard: hold a loopback port for the process lifetime.
    // A second launch finds the port taken and exits immediately instead of
    // opening a duplicate (often black/unpainted) window.
    let _instance_guard = match std::net::TcpListener::bind("127.0.0.1:47821") {
        Ok(l) => l,
        Err(_) => return Ok(()),
    };
    // Force the CPU (software) renderer BEFORE creating any window.
    // The default OpenGL/femtovg path glitches (dead buttons, shifted hit
    // areas) with some Windows GPU drivers on frameless transparent windows
    // (slint-ui/slint#9384). The software renderer is driver-independent
    // and fast enough for this UI. If selection fails we silently fall back
    // to the default backend.
    let _ = slint::BackendSelector::new()
        .renderer_name("software".to_string())
        .select();
    let db = Db::open()?;
    let setup_needed = !db.has_owner();
    let settings = db.get_settings();
    let lang: i32 = if settings.language == "en" { 1 } else if settings.language == "ar" { 2 } else if settings.language == "es" { 3 } else if settings.language == "de" { 4 } else { 0 };

    let state: Shared = Rc::new(RefCell::new(AppState {
        db,
        user: None,
        lang,
        search: String::new(),
        selected_member_id: String::new(),
        cart: Vec::new(),
        palette: Vec::new(),
    }));

    let ui = MainWindow::new()?;
    ui.set_lang(lang);
    ui.set_setup_needed(setup_needed);
    ui.set_logged_in(false);
    ui.set_gym_name(settings.name.clone().into());
    {
        let st = state.borrow();
        refresh_all(&ui, &st);
    }

    // -- reset app (forgotten owner password escape hatch) ----------------------
    {
        let stc = Rc::clone(&state);
        let weak = ui.as_weak();
        ui.on_reset_app(move || {
            let ui = weak.unwrap();
            let mut st = stc.borrow_mut();
            match st.db.wipe_all() {
                Ok(()) => {
                    st.user = None;
                    st.search.clear();
                    st.selected_member_id.clear();
                    st.cart.clear();
                    drop(st);
                    ui.set_logged_in(false);
                    ui.set_setup_needed(true);
                    ui.set_recovery_mode(false);
                    ui.set_reset_confirm(false);
                    ui.set_gym_name("GymFlow".into());
                    ui.set_user_name("".into());
                    ui.set_user_role("".into());
                    ui.set_user_role_code("".into());
                    ui.set_li_email("".into());
                    ui.set_li_pass("".into());
                    ui.set_li_pin("".into());
                    ui.set_status_msg("".into());
                    refresh_all(&ui, &stc.borrow());
                    say_raw(&ui, "Application réinitialisée. Créez un nouveau compte propriétaire.".to_string(), false);
                }
                Err(e) => say_raw(&ui, e, true),
            }
        });
    }

    // -- command palette --------------------------------------------------------
    {
        let stc = Rc::clone(&state);
        let weak = ui.as_weak();
        ui.on_palette_search(move |q| {
            let ui = weak.unwrap();
            let mut st = stc.borrow_mut();
            let items = build_palette(&st, &q);
            st.palette = items.clone();
            drop(st);
            ui.set_palette_items(models(items));
        });
        let stc2 = Rc::clone(&state);
        let weak2 = ui.as_weak();
        ui.on_palette_go(move |page, act| {
            let ui = weak2.unwrap();
            palette_go(&stc2, &ui, page, act);
        });
        let stc3 = Rc::clone(&state);
        let weak3 = ui.as_weak();
        ui.on_palette_accept(move || {
            let ui = weak3.unwrap();
            let idx = ui.get_palette_sel().max(0) as usize;
            let picked = stc3.borrow().palette.get(idx).cloned();
            if let Some(it) = picked {
                palette_go(&stc3, &ui, it.page, it.act);
            }
        });
        let stc4 = Rc::clone(&state);
        let weak4 = ui.as_weak();
        ui.on_palette_move(move |down| {
            let ui = weak4.unwrap();
            let st = stc4.borrow();
            let n = st.palette.len();
            if n == 0 { return; }
            let cur = ui.get_palette_sel().max(0) as usize;
            let next = if down { (cur + 1) % n } else if cur == 0 { n - 1 } else { cur - 1 };
            ui.set_palette_sel(next as i32);
        });
    }

    // -- setup (first run only) -------------------------------------------------
    {
        let stc = Rc::clone(&state);
        let weak = ui.as_weak();
        ui.on_setup(move |gym, email, pass| {
            let ui = weak.unwrap();
            let mut st = stc.borrow_mut();
            if pass.len() < 4 {
                say(&ui, st.lang, "Mot de passe trop court (4+ caractères).", "Password too short (4+ characters).", "كلمة المرور قصيرة جدًا (4 أحرف على الأقل).", "Contraseña demasiado corta (4+ caracteres).", "Passwort zu kurz (mind. 4 Zeichen).", true);
                return;
            }
            if email.trim().is_empty() {
                say(&ui, st.lang, "E-mail requis.", "Email required.", "البريد الإلكتروني مطلوب.", "El correo es obligatorio.", "E-Mail erforderlich.", true);
                return;
            }
            let hash = auth::hash_secret(&pass);
            let name = if gym.trim().is_empty() { "Owner".to_string() } else { gym.trim().to_string() };
            if let Err(e) = st.db.create_user(&name, email.trim(), &hash, "owner", "") {
                say_raw(&ui, e, true);
                return;
            }
            let mut s = st.db.get_settings();
            if !gym.trim().is_empty() {
                s.name = gym.trim().to_string();
            }
            s.language = if st.lang == 1 { "en".into() } else if st.lang == 2 { "ar".into() } else if st.lang == 3 { "es".into() } else if st.lang == 4 { "de".into() } else { "fr".into() };
            let _ = st.db.save_settings(&s);
            st.user = st.db.user_by_email(email.trim());
            drop(st);
            after_login(&ui, &stc.borrow());
            let st = stc.borrow();
            say(&ui, st.lang, "Compte propriétaire créé. Bienvenue !", "Owner account created. Welcome!", "تم إنشاء حساب المالك. مرحبًا!", "Cuenta de propietario creada. ¡Bienvenido!", "Inhaberkonto erstellt. Willkommen!", false);
        });
    }

    // -- login (owner) ------------------------------------------------------------
    {
        let stc = Rc::clone(&state);
        let weak = ui.as_weak();
        ui.on_login(move |email, pass| {
            let ui = weak.unwrap();
            let mut st = stc.borrow_mut();
            match st.db.user_by_email(email.trim()) {
                Some(u) if auth::verify_secret(&pass, &u.password_hash) => {
                    st.user = Some(u);
                    drop(st);
                    after_login(&ui, &stc.borrow());
                }
                _ => say(&ui, st.lang, "E-mail ou mot de passe incorrect.", "Incorrect email or password.", "البريد أو كلمة المرور غير صحيحة.", "Correo o contraseña incorrectos.", "Falsche E-Mail oder Passwort.", true),
            }
        });
    }

    // -- login (staff PIN) ----------------------------------------------------------
    {
        let stc = Rc::clone(&state);
        let weak = ui.as_weak();
        ui.on_login_pin(move |pin| {
            let ui = weak.unwrap();
            let mut st = stc.borrow_mut();
            let staff = st.db.staff_users();
            let mut found: Option<User> = None;
            for u in staff {
                let ph = st.db.pin_hash_of_staff(&u.id);
                if !ph.is_empty() && auth::verify_secret(&pin, &ph) {
                    found = Some(u);
                    break;
                }
            }
            match found {
                Some(u) => {
                    st.user = Some(u);
                    drop(st);
                    after_login(&ui, &stc.borrow());
                }
                None => say(&ui, st.lang, "PIN incorrect.", "Incorrect PIN.", "رمز PIN غير صحيح.", "PIN incorrecto.", "Falsche PIN.", true),
            }
        });
    }

    // -- logout -----------------------------------------------------------------------
    {
        let stc = Rc::clone(&state);
        let weak = ui.as_weak();
        ui.on_logout(move || {
            let ui = weak.unwrap();
            let mut st = stc.borrow_mut();
            st.user = None;
            st.selected_member_id.clear();
            st.cart.clear();
            ui.set_logged_in(false);
            ui.set_user_role_code("".into());
            ui.set_page(0);
        });
    }

    // -- recovery ----------------------------------------------------------------------
    {
        let stc = Rc::clone(&state);
        let weak = ui.as_weak();
        ui.on_recover(move |url, key, email, pass| {
            let ui = weak.unwrap();
            let mut st = stc.borrow_mut();
            let cfg = sync::SupabaseCfg {
                url: url.to_string(),
                service_key: key.to_string(),
                anon_key: String::new(),
            };
            match sync::recover(&st.db, &cfg, email.trim(), &pass) {
                Ok(_) => {
                    sync::save_cfg(&cfg);
                    // Ensure a local login exists with these credentials.
                    let hash = auth::hash_secret(&pass);
                    if let Some(u) = st.db.user_by_email(email.trim()) {
                        let _ = st.db.conn.execute(
                            "UPDATE app_users SET password_hash=?1 WHERE id=?2",
                            rusqlite::params![hash, u.id],
                        );
                    } else {
                        let _ = st.db.create_user(email.trim(), email.trim(), &hash, "owner", "");
                    }
                    st.user = st.db.user_by_email(email.trim());
                    // Adopt recovered language if present.
                    let s = st.db.get_settings();
                    st.lang = if s.language == "en" { 1 } else if s.language == "ar" { 2 } else if s.language == "es" { 3 } else if s.language == "de" { 4 } else { 0 };
                    ui.set_lang(st.lang);
                    drop(st);
                    after_login(&ui, &stc.borrow());
                    let st = stc.borrow();
                    say(&ui, st.lang, "Données restaurées depuis Supabase. Bienvenue !", "Data restored from Supabase. Welcome!", "تمت استعادة البيانات من Supabase. مرحبًا!", "Datos restaurados desde Supabase. ¡Bienvenido!", "Daten von Supabase wiederhergestellt. Willkommen!", false);
                }
                Err(e) => say_raw(&ui, e, true),
            }
        });
    }

    // -- language -----------------------------------------------------------------------
    {
        let stc = Rc::clone(&state);
        let weak = ui.as_weak();
        ui.on_tr(|lang, key| i18n::lookup(lang, &key).map(|s| s.to_string()).unwrap_or_else(|| key.to_string()).into());
        ui.on_set_lang(move |l| {
            let ui = weak.unwrap();
            let mut st = stc.borrow_mut();
            st.lang = if l == 1 { 1 } else { 0 };
            ui.set_lang(st.lang);
            refresh_all(&ui, &st);
            // Re-localize the role label too.
            if st.user.is_some() {
                drop(st);
                after_login_role_refresh(&ui, &stc.borrow());
            }
        });
    }

    // -- refresh --------------------------------------------------------------------------
    {
        let stc = Rc::clone(&state);
        let weak = ui.as_weak();
        ui.on_refresh_all(move || {
            let ui = weak.unwrap();
            let st = stc.borrow();
            refresh_all(&ui, &st);
            say(&ui, st.lang, "Données actualisées.", "Data refreshed.", "تم تحديث البيانات.", "Datos actualizados.", "Daten aktualisiert.", false);
        });
    }

    // -- members ----------------------------------------------------------------------------
    {
        let stc = Rc::clone(&state);
        let weak = ui.as_weak();
        ui.on_search_members(move |q| {
            let ui = weak.unwrap();
            let mut st = stc.borrow_mut();
            st.search = q.to_string();
            refresh_all(&ui, &st);
        });
    }
    {
        let stc = Rc::clone(&state);
        let weak = ui.as_weak();
        ui.on_add_member(move |name, phone, email| {
            let ui = weak.unwrap();
            let mut st = stc.borrow_mut();
            match st.db.add_member(&name, &phone, &email, &actor(&st)) {
                Ok(m) => {
                    st.selected_member_id = m.id.clone();
                    ui.set_mf_name("".into());
                    ui.set_mf_phone("".into());
                    ui.set_mf_email("".into());
                    refresh_all(&ui, &st);
                    say_raw(
                        &ui,
                        i18n::pick(st.lang, &format!("Membre ajouté — code carte : {}", m.member_code), &format!("Member added — card code: {}", m.member_code), &format!("تمت إضافة العضو — رمز البطاقة: {}", m.member_code), &format!("Miembro añadido — código de tarjeta: {}", m.member_code), &format!("Mitglied hinzugefügt — Kartencode: {}", m.member_code)),
                        false,
                    );
                }
                Err(e) => say_raw(&ui, e, true),
            }
        });
    }
    {
        let stc = Rc::clone(&state);
        let weak = ui.as_weak();
        ui.on_select_member(move |id| {
            let ui = weak.unwrap();
            let mut st = stc.borrow_mut();
            st.selected_member_id = id.to_string();
            fill_selection(&ui, &st);
        });
    }
    {
        let stc = Rc::clone(&state);
        let weak = ui.as_weak();
        ui.on_delete_member(move || {
            let ui = weak.unwrap();
            let mut st = stc.borrow_mut();
            if !require(&ui, &st, "delete_member") { return; }
            if st.selected_member_id.is_empty() {
                say(&ui, st.lang, "Sélectionnez d'abord un membre.", "Select a member first.", "اختر عضوًا أولًا.", "Selecciona primero un miembro.", "Wählen Sie zuerst ein Mitglied.", true);
                return;
            }
            let id = st.selected_member_id.clone();
            match st.db.soft_delete_member(&id, &actor(&st)) {
                Ok(()) => {
                    st.selected_member_id.clear();
                    refresh_all(&ui, &st);
                    say(&ui, st.lang, "Membre supprimé.", "Member deleted.", "تم حذف العضو.", "Miembro eliminado.", "Mitglied gelöscht.", false);
                }
                Err(e) => say_raw(&ui, e, true),
            }
        });
    }

    // -- subscriptions & plans ------------------------------------------------------------------
    {
        let stc = Rc::clone(&state);
        let weak = ui.as_weak();
        ui.on_create_subscription(move |plan_idx| {
            let ui = weak.unwrap();
            let mut st = stc.borrow_mut();
            if !require(&ui, &st, "manage_subs") { return; }
            if st.selected_member_id.is_empty() {
                say(&ui, st.lang, "Sélectionnez un membre (page Membres).", "Select a member (Members page).", "اختر عضوًا (صفحة الأعضاء).", "Selecciona un miembro (página Miembros).", "Wählen Sie ein Mitglied (Mitglieder-Seite).", true);
                return;
            }
            let plans = st.db.list_plans();
            let idx = plan_idx.max(0) as usize;
            match plans.get(idx) {
                Some(plan) => {
                    let pid = plan.id.clone();
                    let mid = st.selected_member_id.clone();
                    match st.db.create_subscription(&mid, &pid, &actor(&st)) {
                        Ok(_) => {
                            refresh_all(&ui, &st);
                            say(&ui, st.lang, "Abonnement créé.", "Subscription created.", "تم إنشاء الاشتراك.", "Suscripción creada.", "Abonnement erstellt.", false);
                        }
                        Err(e) => say_raw(&ui, e, true),
                    }
                }
                None => say(&ui, st.lang, "Aucune formule. Créez-en une page Abonnements.", "No plan yet. Create one on the Subscriptions page.", "لا خطة بعد. أنشئ واحدة من صفحة الاشتراكات.", "Aún no hay planes. Crea uno en la página de Suscripciones.", "Noch kein Tarif. Erstellen Sie einen auf der Abonnements-Seite.", true),
            }
        });
    }
    {
        let stc = Rc::clone(&state);
        let weak = ui.as_weak();
        ui.on_add_plan(move |name_fr, name_en, price, days, payment_link| {
            let ui = weak.unwrap();
            let mut st = stc.borrow_mut();
            if !require(&ui, &st, "manage_subs") { return; }
            let p = parse_amount(&price);
            let d = parse_int(&days, 30);
            match st.db.add_plan(&name_fr, &name_en, p, d, &payment_link, &actor(&st)) {
                Ok(_) => {
                    ui.set_np_name_fr("".into());
                    ui.set_np_name_en("".into());
                    ui.set_np_price("".into());
                    ui.set_np_days("".into());
                    ui.set_np_payment_link("".into());
                    refresh_all(&ui, &st);
                    say(&ui, st.lang, "Formule ajoutée.", "Plan added.", "تمت إضافة الخطة.", "Plan añadido.", "Tarif hinzugefügt.", false);
                }
                Err(e) => say_raw(&ui, e, true),
            }
        });
    }
    {
        let stc = Rc::clone(&state);
        let weak = ui.as_weak();
        ui.on_set_plan_payment_link(move |id, link| {
            let ui = weak.unwrap();
            let mut st = stc.borrow_mut();
            if !require(&ui, &st, "manage_subs") { return; }
            match st.db.set_plan_payment_link(&id, &link, &actor(&st)) {
                Ok(()) => {
                    refresh_all(&ui, &st);
                    say(&ui, st.lang, "Lien de paiement enregistré.", "Payment link saved.", "تم حفظ رابط الدفع.", "Enlace de pago guardado.", "Zahlungslink gespeichert.", false);
                }
                Err(e) => say_raw(&ui, e, true),
            }
        });
    }
    {
        let stc = Rc::clone(&state);
        let weak = ui.as_weak();
        ui.on_freeze_sub(move |id| {
            let ui = weak.unwrap();
            let st = stc.borrow();
            if !require(&ui, &st, "manage_subs") { return; }
            match st.db.freeze_subscription(&id, &actor(&st)) {
                Ok(()) => {
                    refresh_all(&ui, &st);
                    say(&ui, st.lang, "Abonnement gelé.", "Subscription frozen.", "تم تجميد الاشتراك.", "Suscripción congelada.", "Abonnement eingefroren.", false);
                }
                Err(e) => say_raw(&ui, e, true),
            }
        });
    }
    {
        let stc = Rc::clone(&state);
        let weak = ui.as_weak();
        ui.on_unfreeze_sub(move |id| {
            let ui = weak.unwrap();
            let st = stc.borrow();
            if !require(&ui, &st, "manage_subs") { return; }
            match st.db.unfreeze_subscription(&id, &actor(&st)) {
                Ok(()) => {
                    refresh_all(&ui, &st);
                    say(&ui, st.lang, "Abonnement réactivé (fin prolongée).", "Subscription reactivated (end extended).", "تمت إعادة تفعيل الاشتراك (تم تمديد النهاية).", "Suscripción reactivada (fin ampliado).", "Abonnement reaktiviert (Ende verlängert).", false);
                }
                Err(e) => say_raw(&ui, e, true),
            }
        });
    }
    {
        let stc = Rc::clone(&state);
        let weak = ui.as_weak();
        ui.on_renew_sub(move |id| {
            let ui = weak.unwrap();
            let st = stc.borrow();
            if !require(&ui, &st, "manage_subs") { return; }
            match st.db.renew_subscription(&id, &actor(&st)) {
                Ok(_) => {
                    refresh_all(&ui, &st);
                    say(&ui, st.lang, "Nouvel abonnement créé (renouvellement).", "New subscription created (renewal).", "تم إنشاء اشتراك جديد (تجديد).", "Nueva suscripción creada (renovación).", "Neues Abonnement erstellt (Verlängerung).", false);
                }
                Err(e) => say_raw(&ui, e, true),
            }
        });
    }

    // -- payments ---------------------------------------------------------------------------------
    {
        let stc = Rc::clone(&state);
        let weak = ui.as_weak();
        ui.on_record_payment(move |amount, method_idx| {
            let ui = weak.unwrap();
            let mut st = stc.borrow_mut();
            if !require(&ui, &st, "record_payment") { return; }
            if st.selected_member_id.is_empty() {
                say(&ui, st.lang, "Sélectionnez un membre (page Membres).", "Select a member (Members page).", "اختر عضوًا (صفحة الأعضاء).", "Selecciona un miembro (página Miembros).", "Wählen Sie ein Mitglied (Mitglieder-Seite).", true);
                return;
            }
            let methods = ["cash", "card", "transfer", "other"];
            let method = methods.get(method_idx.max(0) as usize).copied().unwrap_or("cash");
            let amt = parse_amount(&amount);
            let mid = st.selected_member_id.clone();
            match st.db.record_payment(&mid, amt, method, &actor(&st)) {
                Ok(receipt) => {
                    ui.set_pay_amount("".into());
                    refresh_all(&ui, &st);
                    say_raw(
                        &ui,
                        i18n::pick(st.lang, &format!("Paiement enregistré — reçu {receipt}"), &format!("Payment recorded — receipt {receipt}"), &format!("تم تسجيل الدفع — الإيصال {receipt}"), &format!("Pago registrado — recibo {receipt}"), &format!("Zahlung erfasst — Beleg {receipt}")),
                        false,
                    );
                }
                Err(e) => say_raw(&ui, e, true),
            }
        });
    }

    // -- attendance -----------------------------------------------------------------------------------
    {
        let stc = Rc::clone(&state);
        let weak = ui.as_weak();
        ui.on_checkin(move |code| {
            let ui = weak.unwrap();
            let st = stc.borrow();
            if !require(&ui, &st, "checkin") { return; }
            match st.db.checkin(&code, &actor(&st)) {
                Ok(name) => {
                    ui.set_att_code("".into());
                    refresh_all(&ui, &st);
                    say_raw(
                        &ui,
                        i18n::pick(st.lang, &format!("Présence validée : {name}"), &format!("Checked in: {name}"), &format!("تم تسجيل الحضور: {name}"), &format!("Entrada registrada: {name}"), &format!("Eingecheckt: {name}")),
                        false,
                    );
                }
                Err(e) => {
                    if e.contains("COOLDOWN") {
                        say(&ui, st.lang, "Passage trop rapproché (anti-repassage).", "Too soon — anti-passback.", "دخول متكرر بسرعة (منع المرور المزدوج).", "Demasiado pronto (anti-reingreso).", "Zu bald — Anti-Wiedereintritt.", true);
                    } else if e.contains("SESSIONS_EXHAUSTED") {
                        say(&ui, st.lang, "Séances épuisées pour ce membre. Pensez au renouvellement.", "No sessions left for this member. Time to renew.", "نفدت حصص هذا العضو. حان وقت التجديد.", "Este miembro no tiene sesiones. Hora de renovar.", "Keine Einheiten mehr für dieses Mitglied. Zeit zur Verlängerung.", true);
                    } else {
                        say(&ui, st.lang, "Code inconnu. Vérifiez le code ou le téléphone.", "Unknown code. Check the code or phone number.", "رمز غير معروف. تحقق من الرمز أو رقم الهاتف.", "Código desconocido. Comprueba el código o el teléfono.", "Unbekannter Code. Prüfen Sie Code oder Telefonnummer.", true);
                    }
                }
            }
        });
    }

    // -- v1.6 : exports / diagnostics / lock / photos / bookings / density ------------------------------------
    {
        let stc = Rc::clone(&state);
        let weak = ui.as_weak();
        ui.on_export_csv(move |kind| {
            let ui = weak.unwrap();
            let st = stc.borrow();
            if !require(&ui, &st, "settings") { return; }
            let lang = st.lang;
            let res: Result<String, String> = match kind {
                0 => {
                    let rows = st.db.list_members("").iter().map(|m| vec![
                        m.full_name.clone(), m.phone.clone(), m.email.clone(), m.member_code.clone(),
                        m.status.clone(), i18n::plan_name(lang, &m.plan_fr, &m.plan_en).to_string(), m.end_date.clone(),
                    ]).collect();
                    write_csv_file("membres", &["Nom", "Téléphone", "E-mail", "Code", "Statut", "Formule", "Fin"], rows)
                }
                1 => {
                    let cur = currency(&st);
                    let rows = st.db.list_payments().iter().map(|pp| vec![
                        pp.date.clone(), pp.member_name.clone(), pp.amount.to_string(), cur.clone(), pp.method.clone(), pp.receipt_no.clone(),
                    ]).collect();
                    write_csv_file("paiements", &["Date", "Membre", "Montant", "Devise", "Méthode", "Reçu"], rows)
                }
                2 => {
                    let cur = currency(&st);
                    let rows = st.db.list_sales_export().iter().map(|(d, e, mth, tot)| vec![
                        d.clone(), e.clone(), mth.clone(), tot.to_string(), cur.clone(),
                    ]).collect();
                    write_csv_file("ventes", &["Date", "Vendeur", "Méthode", "Total", "Devise"], rows)
                }
                _ => {
                    let cur = currency(&st);
                    let rows = st.db.list_expenses().iter().map(|e| vec![
                        e.title.clone(), e.category.clone(), e.amount.to_string(), cur.clone(), e.spent_at.clone(),
                    ]).collect();
                    write_csv_file("depenses", &["Titre", "Catégorie", "Montant", "Devise", "Date"], rows)
                }
            };
            match res {
                Ok(path) => say_raw(&ui, i18n::pick(lang, &format!("Export créé : {path}"), &format!("Export created: {path}"), &format!("تم إنشاء التصدير: {path}"), &format!("Exportación creada: {path}"), &format!("Export erstellt: {path}")), false),
                Err(e) => say_raw(&ui, e, true),
            }
        });

        let stc = Rc::clone(&state);
        let weak = ui.as_weak();
        ui.on_diagnostics(move || {
            let ui = weak.unwrap();
            let st = stc.borrow();
            if !require(&ui, &st, "settings") { return; }
            let dir = db::app_data_dir();
            let db_path = db::Db::db_path();
            let size = std::fs::metadata(&db_path).map(|mm| mm.len()).unwrap_or(0);
            let stats = st.db.stats();
            let last_backup = st.db.meta_get("last_auto_backup").unwrap_or_default();
            let text = format!(
                "GymFlow diagnostics\n===================\nversion: {}\ndate: {}\ndb: {}\ndb_size_bytes: {}\nintegrity_ok: {}\nactive_members: {}\ncheckins_today: {}\nsync_configured: {}\nlast_auto_backup: {}\nbackups_dir: {}\ncrash_log: {}\n",
                env!("CARGO_PKG_VERSION"), db::now_iso(), db_path.display(), size,
                st.db.integrity_ok(), stats.active_members, stats.checkins_today, sync::cfg_is_set(),
                last_backup, dir.join("backups").display(), dir.join("crash.log").display()
            );
            let dest = dir.join("diagnostics.txt");
            match std::fs::write(&dest, text) {
                Ok(()) => {
                    let pp = dest.display().to_string();
                    say_raw(&ui, i18n::pick(st.lang, &format!("Diagnostic créé : {pp}"), &format!("Diagnostics created: {pp}"), &format!("تم إنشاء التشخيص: {pp}"), &format!("Diagnóstico creado: {pp}"), &format!("Diagnose erstellt: {pp}")), false);
                }
                Err(e) => say_raw(&ui, e.to_string(), true),
            }
        });

        let stc = Rc::clone(&state);
        let weak = ui.as_weak();
        ui.on_add_branch(move || {
            let ui = weak.unwrap();
            let mut st = stc.borrow_mut();
            if !require(&ui, &st, "settings") { return; }
            let name = ui.get_s_branch_name().to_string();
            let city = ui.get_s_branch_city().to_string();
            let actor = actor(&st);
            match st.db.add_branch(&name, &city, &actor) {
                Ok(_) => {
                    ui.set_s_branch_name("".into());
                    ui.set_s_branch_city("".into());
                    fill_settings(&ui, &st);
                    say(&ui, st.lang, "Succursale ajoutée.", "Branch added.", "تمت إضافة الفرع.", "Sucursal añadida.", "Standort hinzugefügt.", false);
                }
                Err(e) => say_raw(&ui, e, true),
            }
        });

        let stc = Rc::clone(&state);
        let weak = ui.as_weak();
        ui.on_use_branch(move |id| {
            let ui = weak.unwrap();
            let mut st = stc.borrow_mut();
            st.db.set_active_branch(&id);
            fill_settings(&ui, &st);
            say(&ui, st.lang, "Succursale active définie.", "Active branch set.", "تم تعيين الفرع الحالي.", "Sucursal activa definida.", "Aktiver Standort festgelegt.", false);
        });

        let stc = Rc::clone(&state);
        let weak = ui.as_weak();
        ui.on_main_branch(move |id| {
            let ui = weak.unwrap();
            let mut st = stc.borrow_mut();
            if !require(&ui, &st, "settings") { return; }
            let actor = actor(&st);
            match st.db.set_main_branch(&id, &actor) {
                Ok(()) => {
                    fill_settings(&ui, &st);
                    say(&ui, st.lang, "Succursale principale définie.", "Main branch set.", "تم تعيين الفرع الرئيسي.", "Sucursal principal definida.", "Hauptstandort festgelegt.", false);
                }
                Err(e) => say_raw(&ui, e, true),
            }
        });

        let stc = Rc::clone(&state);
        let weak = ui.as_weak();
        ui.on_toggle_crash(move || {
            let ui = weak.unwrap();
            let mut st = stc.borrow_mut();
            let cur = st.db.meta_get("crash_reporting").as_deref() == Some("1");
            let _ = st.db.meta_set("crash_reporting", if cur { "0" } else { "1" });
            ui.set_crash_optin(!cur);
            say(&ui, st.lang, "Rapports d'incident anonymes mis à jour.", "Anonymous crash reports updated.", "تم تحديث تقارير الأعطال المجهولة.", "Informes anónimos de fallos actualizados.", "Anonyme Absturzberichte aktualisiert.", false);
        });

        let stc = Rc::clone(&state);
        let weak = ui.as_weak();
        ui.on_install_update(move || {
            let ui = weak.unwrap();
            let lang0 = stc.borrow().lang;
            say(&ui, lang0, "Recherche de la mise à jour…", "Checking for updates…", "البحث عن التحديث…", "Buscando actualizaciones…", "Suche nach Updates…", false);
            let w2 = ui.as_weak();
            std::thread::spawn(move || {
                let fail = |w2: &slint::Weak<MainWindow>, lang0: i32, fr: &str, en: &str, ar: &str, es: &str, de: &str| {
                    let (fr, en, ar, es, de) = (fr.to_string(), en.to_string(), ar.to_string(), es.to_string(), de.to_string());
                    let _ = w2.upgrade_in_event_loop(move |ui| {
                        say(&ui, lang0, &fr, &en, &ar, &es, &de, true);
                    });
                };
                let cur = env!("CARGO_PKG_VERSION").to_string();
                match fetch_latest_release() {
                    Some((ver, url)) if version_gt(&ver, &cur) => match download_file(&url, &update_path()) {
                        Ok(()) => {
                            let _ = w2.upgrade_in_event_loop(move |_ui| {
                                let _ = std::process::Command::new(update_path()).spawn();
                                slint::quit_event_loop();
                            });
                        }
                        Err(_) => fail(&w2, lang0, "Échec du téléchargement de la mise à jour.", "Update download failed.", "فشل تنزيل التحديث.", "Error al descargar la actualización.", "Update-Download fehlgeschlagen."),
                    },
                    Some(_) => fail(&w2, lang0, "Vous avez déjà la dernière version.", "You already have the latest version.", "لديك أحدث نسخة بالفعل.", "Ya tienes la última versión.", "Sie haben bereits die neueste Version."),
                    None => fail(&w2, lang0, "Impossible de vérifier les mises à jour (réseau).", "Could not check for updates (network).", "تعذر التحقق من التحديثات (الشبكة).", "No se pudo buscar actualizaciones (red).", "Updates konnten nicht geprüft werden (Netzwerk)."),
                }
            });
        });

        let stc = Rc::clone(&state);
        let weak = ui.as_weak();
        ui.on_unlock(move |pass| {
            let ui = weak.unwrap();
            let st = stc.borrow();
            let ok = match &st.user {
                Some(u) => auth::verify_secret(&pass, &u.password_hash),
                None => false,
            };
            if ok {
                ui.set_locked(false);
                ui.set_lk_pass("".into());
            } else {
                say(&ui, st.lang, "Mot de passe incorrect.", "Incorrect password.", "كلمة المرور غير صحيحة.", "Contraseña incorrecta.", "Falsches Passwort.", true);
            }
        });

        let weak = ui.as_weak();
        ui.on_open_url(move |url| {
            let _ = weak.unwrap();
            open_url(&url);
        });

        let stc = Rc::clone(&state);
        let weak = ui.as_weak();
        ui.on_pick_photo(move || {
            let ui = weak.unwrap();
            let (member_id, lang) = {
                let st = stc.borrow();
                (st.selected_member_id.clone(), st.lang)
            };
            if member_id.is_empty() {
                say(&ui, lang, "Sélectionnez d'abord un membre.", "Select a member first.", "اختر عضوًا أولًا.", "Selecciona primero un miembro.", "Wählen Sie zuerst ein Mitglied.", true);
                return;
            }
            let picked = rfd::FileDialog::new()
                .set_title("Photo du membre")
                .add_filter("Images", &["jpg", "jpeg", "png", "webp", "bmp"])
                .pick_file();
            if let Some(src) = picked {
                if let Ok(md) = std::fs::metadata(&src) {
                    if md.len() > 3_000_000 {
                        say(&ui, lang, "Photo trop volumineuse (max 3 Mo).", "Photo too large (max 3 MB).", "الصورة كبيرة جدًا (3MB كحد أقصى).", "Foto demasiado grande (máx. 3 MB).", "Foto zu groß (max. 3 MB).", true);
                        return;
                    }
                }
                let dir = photos_dir();
                let _ = std::fs::create_dir_all(&dir);
                let fname = format!("{member_id}.jpg");
                match std::fs::copy(&src, dir.join(&fname)) {
                    Ok(_) => {
                        let mut st = stc.borrow_mut();
                        let actor = actor(&st);
                        match st.db.set_member_photo(&member_id, &fname, &actor) {
                            Ok(()) => {
                                fill_selection(&ui, &st);
                                refresh_all(&ui, &st);
                                say(&ui, st.lang, "Photo mise à jour.", "Photo updated.", "تم تحديث الصورة.", "Foto actualizada.", "Foto aktualisiert.", false);
                            }
                            Err(e) => say_raw(&ui, e, true),
                        }
                    }
                    Err(e) => say_raw(&ui, e.to_string(), true),
                }
            }
        });

        let stc = Rc::clone(&state);
        let weak = ui.as_weak();
        ui.on_remove_photo(move || {
            let ui = weak.unwrap();
            let mut st = stc.borrow_mut();
            if st.selected_member_id.is_empty() { return; }
            let id = st.selected_member_id.clone();
            let actor = actor(&st);
            if st.db.set_member_photo(&id, "", &actor).is_ok() {
                let _ = std::fs::remove_file(photos_dir().join(format!("{id}.jpg")));
                fill_selection(&ui, &st);
                refresh_all(&ui, &st);
            }
        });

        let stc = Rc::clone(&state);
        let weak = ui.as_weak();
        ui.on_set_booking_status(move |id, status| {
            let ui = weak.unwrap();
            let st = stc.borrow();
            if !require(&ui, &st, "pos") { return; }
            match st.db.set_booking_status(&id, &status, &actor(&st)) {
                Ok(()) => refresh_all(&ui, &st),
                Err(e) => say_raw(&ui, e, true),
            }
        });

        let stc = Rc::clone(&state);
        let weak = ui.as_weak();
        ui.on_toggle_density(move || {
            let ui = weak.unwrap();
            let next = !ui.get_compact_mode();
            ui.set_compact_mode(next);
            let st = stc.borrow();
            let _ = st.db.meta_set("compact_mode", if next { "1" } else { "0" });
        });
    }

    // -- trainers & classes -------------------------------------------------------------------------------
    {
        let stc = Rc::clone(&state);
        let weak = ui.as_weak();
        ui.on_add_trainer(move |name, spec_fr, spec_en| {
            let ui = weak.unwrap();
            let st = stc.borrow();
            if !require(&ui, &st, "manage_trainers") { return; }
            match st.db.add_trainer(&name, &spec_fr, &spec_en, &actor(&st)) {
                Ok(_) => {
                    ui.set_tr_name("".into());
                    ui.set_tr_spec_fr("".into());
                    ui.set_tr_spec_en("".into());
                    refresh_all(&ui, &st);
                    say(&ui, st.lang, "Coach ajouté.", "Coach added.", "تمت إضافة المدرب.", "Entrenador añadido.", "Trainer hinzugefügt.", false);
                }
                Err(e) => say_raw(&ui, e, true),
            }
        });
    }
    {
        let stc = Rc::clone(&state);
        let weak = ui.as_weak();
        ui.on_add_program(move |title_fr, title_en, body_fr, body_en, plan_idx| {
            let ui = weak.unwrap();
            let st = stc.borrow();
            if !require(&ui, &st, "manage_trainers") { return; }
            let plan_id = if plan_idx <= 0 {
                String::new()
            } else {
                st.db
                    .list_plans()
                    .get((plan_idx - 1) as usize)
                    .map(|p| p.id.clone())
                    .unwrap_or_default()
            };
            match st.db.add_program(&title_fr, &title_en, &body_fr, &body_en, &plan_id, &actor(&st)) {
                Ok(_) => {
                    ui.set_pr_title_fr("".into());
                    ui.set_pr_title_en("".into());
                    ui.set_pr_body_fr("".into());
                    ui.set_pr_body_en("".into());
                    refresh_all(&ui, &st);
                    say(&ui, st.lang, "Programme ajouté.", "Program added.", "تمت إضافة البرنامج.", "Programa añadido.", "Plan hinzugefügt.", false);
                }
                Err(e) => say_raw(&ui, e, true),
            }
        });
        let stc = Rc::clone(&state);
        let weak = ui.as_weak();
        ui.on_delete_program(move |id| {
            let ui = weak.unwrap();
            let st = stc.borrow();
            if !require(&ui, &st, "manage_trainers") { return; }
            match st.db.delete_program(&id, &actor(&st)) {
                Ok(_) => {
                    refresh_all(&ui, &st);
                    say(&ui, st.lang, "Programme supprimé.", "Program deleted.", "تم حذف البرنامج.", "Programa eliminado.", "Plan gelöscht.", false);
                }
                Err(e) => say_raw(&ui, e, true),
            }
        });
        let stc = Rc::clone(&state);
        let weak = ui.as_weak();
        ui.on_convert_booking(move |id| {
            let ui = weak.unwrap();
            let st = stc.borrow();
            if !require(&ui, &st, "pos") { return; }
            match st.db.convert_booking(&id, &actor(&st)) {
                Ok(_) => {
                    refresh_all(&ui, &st);
                    say(&ui, st.lang, "Membre créé.", "Member created.", "تم إنشاء العضو.", "Miembro creado.", "Mitglied erstellt.", false);
                }
                Err(e) => say_raw(&ui, e, true),
            }
        });
        let stc = Rc::clone(&state);
        let weak = ui.as_weak();
        ui.on_add_body_log(move |weight| {
            let ui = weak.unwrap();
            let st = stc.borrow();
            if st.selected_member_id.is_empty() {
                say(&ui, st.lang, "Sélectionnez d'abord un membre.", "Select a member first.", "اختر عضوًا أولًا.", "Selecciona primero un miembro.", "Wählen Sie zuerst ein Mitglied.", true);
                return;
            }
            let mid = st.selected_member_id.clone();
            match weight.trim().replace(',', ".").parse::<f64>() {
                Ok(w) => match st.db.add_body_log(&mid, w, "", &actor(&st)) {
                    Ok(_) => {
                        ui.set_wg_weight("".into());
                        fill_selection(&ui, &st);
                        say(&ui, st.lang, "Poids enregistré.", "Weight saved.", "تم حفظ الوزن.", "Peso guardado.", "Gewicht gespeichert.", false);
                    }
                    Err(e) => say_raw(&ui, e, true),
                },
                Err(_) => say(&ui, st.lang, "Poids invalide.", "Invalid weight.", "وزن غير صالح.", "Peso no válido.", "Ungültiges Gewicht.", true),
            }
        });
        let stc = Rc::clone(&state);
        let weak = ui.as_weak();
        ui.on_add_workout_log(move |exercise, detail| {
            let ui = weak.unwrap();
            let st = stc.borrow();
            if st.selected_member_id.is_empty() {
                say(&ui, st.lang, "Sélectionnez d'abord un membre.", "Select a member first.", "اختر عضوًا أولًا.", "Selecciona primero un miembro.", "Wählen Sie zuerst ein Mitglied.", true);
                return;
            }
            let mid = st.selected_member_id.clone();
            match st.db.add_workout_log(&mid, &exercise, &detail, &actor(&st)) {
                Ok(_) => {
                    ui.set_wl_exercise("".into());
                    ui.set_wl_detail("".into());
                    fill_selection(&ui, &st);
                    say(&ui, st.lang, "Entraînement enregistré.", "Workout saved.", "تم حفظ التمرين.", "Entrenamiento guardado.", "Training gespeichert.", false);
                }
                Err(e) => say_raw(&ui, e, true),
            }
        });
        let stc = Rc::clone(&state);
        let weak = ui.as_weak();
        ui.on_add_class(move |title_fr, title_en, day, start, end, trainer_idx, capacity| {
            let ui = weak.unwrap();
            let st = stc.borrow();
            if !require(&ui, &st, "manage_trainers") { return; }
            let trainers = st.db.list_trainers();
            let tid = if trainer_idx <= 0 {
                String::new()
            } else {
                trainers
                    .get((trainer_idx - 1) as usize)
                    .map(|t| t.id.clone())
                    .unwrap_or_default()
            };
            let cap: i64 = capacity.trim().parse::<i64>().unwrap_or(0);
            match st.db.add_class(&title_fr, &title_en, &tid, day as i64, &start, &end, cap, &actor(&st)) {
                Ok(_) => {
                    ui.set_cl_title_fr("".into());
                    ui.set_cl_title_en("".into());
                    ui.set_cl_capacity("".into());
                    refresh_all(&ui, &st);
                    say(&ui, st.lang, "Cours ajouté au planning.", "Class added to the schedule.", "تمت إضافة الحصة إلى الجدول.", "Clase añadida al horario.", "Kurs zum Stundenplan hinzugefügt.", false);
                }
                Err(e) => say_raw(&ui, e, true),
            }
        });
    }

    // -- shop ------------------------------------------------------------------------------------------------
    {
        let stc = Rc::clone(&state);
        let weak = ui.as_weak();
        ui.on_add_product(move |name, price, stock| {
            let ui = weak.unwrap();
            let st = stc.borrow();
            if !require(&ui, &st, "pos_manage") { return; }
            match st.db.add_product(&name, parse_amount(&price), parse_int(&stock, 0), &actor(&st)) {
                Ok(_) => {
                    ui.set_pr_name("".into());
                    ui.set_pr_price("".into());
                    ui.set_pr_stock("".into());
                    refresh_all(&ui, &st);
                    say(&ui, st.lang, "Produit ajouté.", "Product added.", "تمت إضافة المنتج.", "Producto añadido.", "Produkt hinzugefügt.", false);
                }
                Err(e) => say_raw(&ui, e, true),
            }
        });
    }
    {
        let stc = Rc::clone(&state);
        let weak = ui.as_weak();
        ui.on_cart_add(move |id| {
            let ui = weak.unwrap();
            let mut st = stc.borrow_mut();
            let found = st.db.list_products().into_iter().find(|p| p.id == id.to_string());
            if let Some(p) = found {
                let in_cart = st.cart.iter().find(|c| c.id == p.id).map(|c| c.qty).unwrap_or(0);
                if p.stock <= in_cart {
                    say(&ui, st.lang, "Rupture de stock.", "Out of stock.", "نفدت الكمية.", "Sin stock.", "Ausverkauft.", true);
                    return;
                }
                if let Some(item) = st.cart.iter_mut().find(|c| c.id == p.id) {
                    item.qty += 1;
                } else {
                    st.cart.push(CartItem { id: p.id, name: p.name, price: p.price, qty: 1 });
                }
                refresh_all(&ui, &st);
            }
        });
    }
    {
        let stc = Rc::clone(&state);
        let weak = ui.as_weak();
        ui.on_cart_remove(move |id| {
            let ui = weak.unwrap();
            let mut st = stc.borrow_mut();
            if let Some(pos) = st.cart.iter().position(|c| c.id == id.to_string()) {
                if st.cart[pos].qty > 1 {
                    st.cart[pos].qty -= 1;
                } else {
                    st.cart.remove(pos);
                }
            }
            refresh_all(&ui, &st);
        });
    }
    {
        let stc = Rc::clone(&state);
        let weak = ui.as_weak();
        ui.on_checkout(move |method_idx| {
            let ui = weak.unwrap();
            let mut st = stc.borrow_mut();
            if !require(&ui, &st, "pos") { return; }
            if st.cart.is_empty() {
                say(&ui, st.lang, "Le panier est vide.", "Cart is empty.", "السلة فارغة.", "El carrito está vacío.", "Warenkorb ist leer.", true);
                return;
            }
            let methods = ["cash", "card", "transfer", "other"];
            let method = methods.get(method_idx.max(0) as usize).copied().unwrap_or("cash");
            let items: Vec<(String, String, f64, i64)> =
                st.cart.iter().map(|c| (c.id.clone(), c.name.clone(), c.price, c.qty)).collect();
            match st.db.create_sale(&items, method, &actor(&st)) {
                Ok(total) => {
                    st.cart.clear();
                    let label = money(&st, total);
                    refresh_all(&ui, &st);
                    say_raw(
                        &ui,
                        i18n::pick(st.lang, &format!("Vente enregistrée : {label}"), &format!("Sale completed: {label}"), &format!("اكتمل البيع: {label}"), &format!("Venta completada: {label}"), &format!("Verkauf abgeschlossen: {label}")),
                        false,
                    );
                }
                Err(e) => say_raw(&ui, e, true),
            }
        });
    }

    // -- expenses ------------------------------------------------------------------------------------------------
    {
        let stc = Rc::clone(&state);
        let weak = ui.as_weak();
        ui.on_add_expense(move |title, category, amount| {
            let ui = weak.unwrap();
            let st = stc.borrow();
            if !require(&ui, &st, "manage_expenses") { return; }
            let cat = if category.trim().is_empty() { "other" } else { category.trim() };
            match st.db.add_expense(&title, cat, parse_amount(&amount), &actor(&st)) {
                Ok(_) => {
                    ui.set_ex_title("".into());
                    ui.set_ex_category("".into());
                    ui.set_ex_amount("".into());
                    refresh_all(&ui, &st);
                    say(&ui, st.lang, "Dépense enregistrée.", "Expense recorded.", "تم تسجيل المصروف.", "Gasto registrado.", "Ausgabe erfasst.", false);
                }
                Err(e) => say_raw(&ui, e, true),
            }
        });
    }

    // -- announcements ----------------------------------------------------------------------------------------------
    {
        let stc = Rc::clone(&state);
        let weak = ui.as_weak();
        ui.on_add_announcement(move |title_fr, title_en, body_fr, body_en, publish| {
            let ui = weak.unwrap();
            let st = stc.borrow();
            if !require(&ui, &st, "announcements") { return; }
            let tfr = if title_fr.trim().is_empty() { title_en.trim() } else { title_fr.trim() };
            let ten = if title_en.trim().is_empty() { title_fr.trim() } else { title_en.trim() };
            match st.db.add_announcement(tfr, ten, &body_fr, &body_en, publish, &actor(&st)) {
                Ok(_) => {
                    ui.set_an_title_fr("".into());
                    ui.set_an_title_en("".into());
                    ui.set_an_body_fr("".into());
                    ui.set_an_body_en("".into());
                    ui.set_an_publish(false);
                    let synced = try_sync(&st);
                    refresh_all(&ui, &st);
                    match synced {
                        Some(r) => say_raw(&ui, format!("{} ({})", i18n::pick(st.lang, "Annonce créée et synchronisée.", "Announcement created and synced.", "تم إنشاء الإعلان ومزامنته.", "Anuncio creado y sincronizado.", "Ankündigung erstellt und synchronisiert."), r), false),
                        None => say(&ui, st.lang, "Annonce créée (liez Supabase pour la publier sur le site).", "Announcement created (link Supabase to publish it on the website).", "تم إنشاء الإعلان (اربط Supabase لنشره على الموقع).", "Anuncio creado (vincula Supabase para publicarlo en la web).", "Ankündigung erstellt (Supabase verbinden, um sie auf der Website zu veröffentlichen).", false),
                    }
                }
                Err(e) => say_raw(&ui, e, true),
            }
        });
    }
    {
        let stc = Rc::clone(&state);
        let weak = ui.as_weak();
        ui.on_toggle_announcement(move |id| {
            let ui = weak.unwrap();
            let st = stc.borrow();
            if !require(&ui, &st, "announcements") { return; }
            match st.db.toggle_announcement(&id, &actor(&st)) {
                Ok(()) => {
                    let _ = try_sync(&st);
                    refresh_all(&ui, &st);
                    say(&ui, st.lang, "Statut de publication mis à jour.", "Publish status updated.", "تم تحديث حالة النشر.", "Estado de publicación actualizado.", "Veröffentlichungsstatus aktualisiert.", false);
                }
                Err(e) => say_raw(&ui, e, true),
            }
        });
    }

    // -- settings ------------------------------------------------------------------------------------------------------
    {
        let stc = Rc::clone(&state);
        let weak = ui.as_weak();
        ui.on_save_settings(move || {
            let ui = weak.unwrap();
            let st = stc.borrow();
            if !require(&ui, &st, "settings") { return; }
            let mut s = st.db.get_settings();
            let name = ui.get_s_name().to_string();
            if !name.trim().is_empty() {
                s.name = name.trim().to_string();
            }
            s.phone = ui.get_s_phone().to_string();
            s.whatsapp = ui.get_s_whatsapp().to_string();
            s.address = ui.get_s_address().to_string();
            s.opens_at = ui.get_s_opens().to_string();
            s.closes_at = ui.get_s_closes().to_string();
            let cur = ui.get_s_currency().to_string();
            if !cur.trim().is_empty() {
                s.currency = cur.trim().to_uppercase();
            }
            let color = ui.get_s_color().to_string();
            if color.trim().starts_with('#') && color.trim().len() >= 4 {
                s.primary_color = color.trim().to_string();
            }
            s.instagram = ui.get_s_instagram().to_string();
            s.facebook = ui.get_s_facebook().to_string();
            s.google_maps_url = ui.get_s_maps().to_string();
            s.payment_link = ui.get_s_payment_link().to_string();
            s.checkin_cooldown_minutes = ui.get_s_cooldown().to_string().trim().parse::<i64>().unwrap_or(0).clamp(0, 1440);
            s.language = if ui.get_s_language() == 1 { "en".into() } else if ui.get_s_language() == 2 { "ar".into() } else if ui.get_s_language() == 3 { "es".into() } else if ui.get_s_language() == 4 { "de".into() } else { "fr".into() };
            s.updated_by_email = actor(&st);
            match st.db.save_settings(&s) {
                Ok(()) => {
                    let synced = try_sync(&st);
                    refresh_all(&ui, &st);
                    match synced {
                        Some(r) => say_raw(&ui, format!("{} ({})", i18n::pick(st.lang, "Paramètres enregistrés et synchronisés.", "Settings saved and synced.", "تم حفظ الإعدادات ومزامنتها.", "Ajustes guardados y sincronizados.", "Einstellungen gespeichert und synchronisiert."), r), false),
                        None => say(&ui, st.lang, "Paramètres enregistrés (local).", "Settings saved (local).", "تم حفظ الإعدادات (محليًا).", "Ajustes guardados (local).", "Einstellungen gespeichert (lokal).", false),
                    }
                }
                Err(e) => say_raw(&ui, e, true),
            }
        });
    }
    {
        let stc = Rc::clone(&state);
        let weak = ui.as_weak();
        ui.on_set_open_bool(move |open| {
            let ui = weak.unwrap();
            let st = stc.borrow();
            if !require(&ui, &st, "settings") { return; }
            let mut s = st.db.get_settings();
            s.is_open = open;
            s.open_mode = "manual".into();
            s.updated_by_email = actor(&st);
            match st.db.save_settings(&s) {
                Ok(()) => {
                    let synced = try_sync(&st);
                    refresh_all(&ui, &st);
                    let base = if open {
                        i18n::pick(st.lang, "Salle marquée OUVERTE — le site est à jour.", "Gym marked OPEN — website updated.", "تم تعليم القاعة كمفتوحة — تم تحديث الموقع.", "Gimnasio marcado como ABIERTO — web actualizada.", "Studio als GEÖFFNET markiert — Website aktualisiert.")
                    } else {
                        i18n::pick(st.lang, "Salle marquée FERMÉE — le site est à jour.", "Gym marked CLOSED — website updated.", "تم تعليم القاعة كمغلقة — تم تحديث الموقع.", "Gimnasio marcado como CERRADO — web actualizada.", "Studio als GESCHLOSSEN markiert — Website aktualisiert.")
                    };
                    match synced {
                        Some(r) => say_raw(&ui, format!("{base} ({r})"), false),
                        None => say_raw(&ui, base, false),
                    }
                }
                Err(e) => say_raw(&ui, e, true),
            }
        });
    }

    // -- supabase ----------------------------------------------------------------------------------------------------------------
    {
        let stc = Rc::clone(&state);
        let weak = ui.as_weak();
    let gym_qr_payload: Rc<RefCell<Option<String>>> = Rc::new(RefCell::new(None));
    {
        let stc = Rc::clone(&state);
        let weak = ui.as_weak();
        let qr = Rc::clone(&gym_qr_payload);
        ui.on_gym_qr_generate(move || {
            let ui = weak.unwrap();
            let st = stc.borrow();
            if !require(&ui, &st, "link_supabase") { return; }
            let url = ui.get_sb_url().to_string();
            let anon = ui.get_sb_anon().to_string();
            let name = ui.get_s_name().to_string();
            let phone = ui.get_s_phone().to_string();
            let wa = ui.get_s_whatsapp().to_string();
            let fb = ui.get_s_facebook().to_string();
            let ig = ui.get_s_instagram().to_string();
            let maps = ui.get_s_maps().to_string();
            match gym_payload_from_fields(&url, &anon, &name, &phone, &wa, &fb, &ig, &maps, &qr) {
                Some(payload) => {
                    if let Some(image) = render_gym_qr(&payload) {
                        ui.set_gym_qr_image(image);
                        ui.set_gym_qr_has_image(true);
                    }
                    ui.set_gym_qr_status(i18n::pick(st.lang, "QR prêt — enregistrez-le ou imprimez-le pour l'accueil.", "QR ready — save it or print it for reception.", "QR جاهز — احفظه أو اطبعه للاستقبال.", "QR listo — guárdalo o imprímelo para recepción.", "QR bereit — speichere ihn oder drucke ihn für den Empfang.").into());
                }
                None => {
                    ui.set_gym_qr_status(i18n::pick(st.lang, "Saisissez d'abord l'URL Supabase et la clé anon, puis générez le QR.", "Enter the Supabase URL and anon key first, then generate the QR.", "أدخل رابط Supabase والمفتاح العام أولًا، ثم أنشئ الـQR.", "Introduce primero la URL de Supabase y la clave anon, y luego genera el QR.", "Gib zuerst die Supabase-URL und den Anon-Key ein und erstelle dann den QR.").into());
                }
            }
        });
    }
    {
        let stc = Rc::clone(&state);
        let weak = ui.as_weak();
        let qr = Rc::clone(&gym_qr_payload);
        ui.on_gym_qr_save(move || {
            let ui = weak.unwrap();
            let st = stc.borrow();
            if !require(&ui, &st, "link_supabase") { return; }
            let url = ui.get_sb_url().to_string();
            let anon = ui.get_sb_anon().to_string();
            let name = ui.get_s_name().to_string();
            let phone = ui.get_s_phone().to_string();
            let wa = ui.get_s_whatsapp().to_string();
            let fb = ui.get_s_facebook().to_string();
            let ig = ui.get_s_instagram().to_string();
            let maps = ui.get_s_maps().to_string();
            let payload = qr.borrow().clone().or_else(|| gym_payload_from_fields(&url, &anon, &name, &phone, &wa, &fb, &ig, &maps, &qr));
            match payload {
                Some(p) => match save_gym_qr_png(&p) {
                    Some(path) => {
                        let base = i18n::pick(st.lang, "Image QR enregistrée :", "QR image saved:", "حُفظت صورة QR في:", "Imagen QR guardada en:", "QR-Bild gespeichert:");
                        ui.set_gym_qr_status(format!("{} {}", base, path.display()).into());
                    }
                    None => {
                        ui.set_gym_qr_status(i18n::pick(st.lang, "Échec de la génération du QR.", "QR generation failed.", "فشل إنشاء الـQR.", "Error al generar el QR.", "QR-Erstellung fehlgeschlagen.").into());
                    }
                },
                None => {
                    ui.set_gym_qr_status(i18n::pick(st.lang, "Saisissez d'abord l'URL Supabase et la clé anon, puis générez le QR.", "Enter the Supabase URL and anon key first, then generate the QR.", "أدخل رابط Supabase والمفتاح العام أولًا، ثم أنشئ الـQR.", "Introduce primero la URL de Supabase y la clave anon, y luego genera el QR.", "Gib zuerst die Supabase-URL und den Anon-Key ein und erstelle dann den QR.").into());
                }
            }
        });
    }
    {
        let stc = Rc::clone(&state);
        let weak = ui.as_weak();
        let qr = Rc::clone(&gym_qr_payload);
        ui.on_gym_qr_open(move || {
            let ui = weak.unwrap();
            let st = stc.borrow();
            if !require(&ui, &st, "link_supabase") { return; }
            let url = ui.get_sb_url().to_string();
            let anon = ui.get_sb_anon().to_string();
            let name = ui.get_s_name().to_string();
            let phone = ui.get_s_phone().to_string();
            let wa = ui.get_s_whatsapp().to_string();
            let fb = ui.get_s_facebook().to_string();
            let ig = ui.get_s_instagram().to_string();
            let maps = ui.get_s_maps().to_string();
            let payload = qr.borrow().clone().or_else(|| gym_payload_from_fields(&url, &anon, &name, &phone, &wa, &fb, &ig, &maps, &qr));
            match payload {
                Some(p) => match save_gym_qr_png(&p) {
                    Some(path) => {
                        let _ = std::process::Command::new("cmd")
                            .arg("/C")
                            .arg("start")
                            .arg("")
                            .arg(path.as_os_str())
                            .spawn();
                        let hint = i18n::pick(st.lang, "Imprimez-la depuis la visionneuse d'images (Ctrl+P).", "Print it from the image viewer (Ctrl+P).", "اطبعها من عارض الصور (Ctrl+P).", "Imprímela desde el visor de imágenes (Ctrl+P).", "Drucke sie aus dem Bildbetrachter (Strg+P).");
                        ui.set_gym_qr_status(format!("{} ({})", hint, path.display()).into());
                    }
                    None => {
                        ui.set_gym_qr_status(i18n::pick(st.lang, "Échec de la génération du QR.", "QR generation failed.", "فشل إنشاء الـQR.", "Error al generar el QR.", "QR-Erstellung fehlgeschlagen.").into());
                    }
                },
                None => {
                    ui.set_gym_qr_status(i18n::pick(st.lang, "Saisissez d'abord l'URL Supabase et la clé anon, puis générez le QR.", "Enter the Supabase URL and anon key first, then generate the QR.", "أدخل رابط Supabase والمفتاح العام أولًا، ثم أنشئ الـQR.", "Introduce primero la URL de Supabase y la clave anon, y luego genera el QR.", "Gib zuerst die Supabase-URL und den Anon-Key ein und erstelle dann den QR.").into());
                }
            }
        });
    }
        ui.on_test_supabase(move |url, service, anon| {
            let ui = weak.unwrap();
            let st = stc.borrow();
            if !require(&ui, &st, "link_supabase") { return; }
            let cfg = sync::SupabaseCfg {
                url: url.to_string(),
                service_key: service.to_string(),
                anon_key: anon.to_string(),
            };
            match sync::test_connection(&cfg) {
                Ok(_) => {
                    ui.set_sb_status(i18n::pick(st.lang, "Connexion réussie.", "Connection successful.", "تم الاتصال بنجاح.", "Conexión correcta.", "Verbindung erfolgreich.").into());
                    say(&ui, st.lang, "Connexion Supabase OK.", "Supabase connection OK.", "اتصال Supabase سليم.", "Conexión con Supabase correcta.", "Supabase-Verbindung OK.", false);
                }
                Err(e) => {
                    ui.set_sb_status(e.clone().into());
                    say_raw(&ui, e, true);
                }
            }
        });
    }
    {
        let stc = Rc::clone(&state);
        let weak = ui.as_weak();
        ui.on_link_supabase(move |url, service, anon| {
            let ui = weak.unwrap();
            let st = stc.borrow();
            if !require(&ui, &st, "link_supabase") { return; }
            let cfg = sync::SupabaseCfg {
                url: url.to_string(),
                service_key: service.to_string(),
                anon_key: anon.to_string(),
            };
            match sync::test_connection(&cfg) {
                Ok(_) => {
                    sync::save_cfg(&cfg);
                    let res = sync::sync_now(&st.db, &cfg);
                    let _ = st.db.meta_set("supabase_linked", "1");
                    ui.set_sb_status(res.clone().into());
                    refresh_all(&ui, &st);
                    say_raw(
                        &ui,
                        format!("{} ({})", i18n::pick(st.lang, "Supabase lié et synchronisé.", "Supabase linked and synced.", "تم ربط Supabase ومزامنته.", "Supabase vinculado y sincronizado.", "Supabase verbunden und synchronisiert."), res),
                        false,
                    );
                }
                Err(e) => {
                    ui.set_sb_status(e.clone().into());
                    say_raw(&ui, e, true);
                }
            }
        });
    }
    {
        let stc = Rc::clone(&state);
        let weak = ui.as_weak();
        ui.on_sync_now(move || {
            let ui = weak.unwrap();
            let st = stc.borrow();
            match sync::load_cfg() {
                Some(cfg) if !cfg.url.is_empty() && !cfg.service_key.is_empty() => {
                    let res = sync::sync_now(&st.db, &cfg);
                    refresh_all(&ui, &st);
                    say_raw(
                        &ui,
                        format!("{} ({})", i18n::pick(st.lang, "Synchronisation terminée.", "Sync complete.", "اكتملت المزامنة.", "Sincronización completada.", "Synchronisierung abgeschlossen."), res),
                        false,
                    );
                }
                _ => say(&ui, st.lang, "Supabase n'est pas lié. Ouvrez Paramètres pour le connecter.", "Supabase is not linked. Open Settings to connect it.", "Supabase غير مربوط. افتح الإعدادات لربطه.", "Supabase no está vinculado. Abre Ajustes para conectarlo.", "Supabase ist nicht verbunden. Öffnen Sie die Einstellungen, um es zu verbinden.", true),
            }
        });
    }

    // -- staff & backup ------------------------------------------------------------------------------------------------------------
    {
        let stc = Rc::clone(&state);
        let weak = ui.as_weak();
        ui.on_add_staff(move |name, pin| {
            let ui = weak.unwrap();
            let st = stc.borrow();
            if !require(&ui, &st, "manage_users") { return; }
            if pin.len() < 4 {
                say(&ui, st.lang, "PIN trop court (4+ chiffres).", "PIN too short (4+ digits).", "رمز PIN قصير جدًا (4 أرقام على الأقل).", "PIN demasiado corto (4+ dígitos).", "PIN zu kurz (mind. 4 Ziffern).", true);
                return;
            }
            let hash = auth::hash_secret(&pin);
            match st.db.create_user(name.trim(), "", "", "staff", &hash) {
                Ok(_) => {
                    ui.set_st_name("".into());
                    ui.set_st_pin("".into());
                    say(&ui, st.lang, "Employé ajouté. Il pourra se connecter par PIN.", "Staff added. They can now sign in with their PIN.", "تمت إضافة الموظف. يمكنه الآن الدخول برمز PIN.", "Personal añadido. Ya puede iniciar sesión con su PIN.", "Personal hinzugefügt. Sie können sich jetzt mit ihrer PIN anmelden.", false);
                }
                Err(e) => say_raw(&ui, e, true),
            }
        });
    }
    {
        let stc = Rc::clone(&state);
        let weak = ui.as_weak();
        ui.on_export_backup(move || {
            let ui = weak.unwrap();
            let st = stc.borrow();
            if !require(&ui, &st, "settings") { return; }
            let dir = db::app_data_dir().join("backups");
            let _ = std::fs::create_dir_all(&dir);
            let stamp = chrono::Local::now().format("%Y%m%d-%H%M%S");
            let dest = dir.join(format!("gymflow-backup-{stamp}.db"));
            match std::fs::copy(db::Db::db_path(), &dest) {
                Ok(_) => {
                    let p = dest.display().to_string();
                    ui.set_backup_path(p.clone().into());
                    say_raw(&ui, i18n::pick(st.lang, &format!("Sauvegarde créée : {p}"), &format!("Backup created: {p}"), &format!("تم إنشاء النسخة الاحتياطية: {p}"), &format!("Copia de seguridad creada: {p}"), &format!("Backup erstellt: {p}")), false);
                }
                Err(e) => say_raw(&ui, e.to_string(), true),
            }
        });
    }


    // -- printing ----------------------------------------------------------------------------------------------------
    {
        let stc = Rc::clone(&state);
        let weak = ui.as_weak();
        ui.on_print_receipt(move |receipt| {
            let ui = weak.unwrap();
            let st = stc.borrow();
            match st.db.payment_by_receipt(&receipt) {
                Ok(pay) => {
                    let s = st.db.get_settings();
                    let amount = money(&st, pay.amount);
                    match print::receipt_html(&s.name, &s.primary_color, &pay.receipt_no, &pay.member_name, &amount, &pay.method, &pay.date) {
                        Ok(path) => say_raw(&ui, i18n::pick(st.lang, &format!("Recu {} pret a imprimer : {}", pay.receipt_no, path.display()), &format!("Receipt {} ready to print: {}", pay.receipt_no, path.display()), &format!("الإيصال {} جاهز للطباعة: {}", pay.receipt_no, path.display()), &format!("Recibo {} listo para imprimir: {}", pay.receipt_no, path.display()), &format!("Beleg {} bereit zum Drucken: {}", pay.receipt_no, path.display())), false),
                        Err(e) => say_raw(&ui, e, true),
                    }
                }
                Err(e) => say_raw(&ui, e, true),
            }
        });
    }
    {
        let stc = Rc::clone(&state);
        let weak = ui.as_weak();
        ui.on_print_card(move || {
            let ui = weak.unwrap();
            let st = stc.borrow();
            if st.selected_member_id.is_empty() {
                say(&ui, st.lang, "Selectionnez d'abord un membre.", "Select a member first.", "اختر عضوًا أولًا.", "Selecciona primero un miembro.", "Wählen Sie zuerst ein Mitglied.", true);
                return;
            }
            match st.db.member_view_by_id(&st.selected_member_id) {
                Ok(m) => {
                    let s = st.db.get_settings();
                    let plan = i18n::plan_name(st.lang, &m.plan_fr, &m.plan_en);
                    match print::member_card_html(&s.name, &s.primary_color, &m.full_name, &m.member_code, &m.phone, &plan, &m.end_date) {
                        Ok(path) => say_raw(&ui, i18n::pick(st.lang, &format!("Carte membre prete a imprimer : {}", path.display()), &format!("Member card ready to print: {}", path.display()), &format!("بطاقة العضو جاهزة للطباعة: {}", path.display()), &format!("Tarjeta de miembro lista para imprimir: {}", path.display()), &format!("Mitgliedskarte bereit zum Drucken: {}", path.display())), false),
                        Err(e) => say_raw(&ui, e, true),
                    }
                }
                Err(e) => say_raw(&ui, e, true),
            }
        });
    }

    // -- demo seed & backup restore -----------------------------------------------------------------------------------
    {
        let stc = Rc::clone(&state);
        let weak = ui.as_weak();
        ui.on_seed_demo(move || {
            let ui = weak.unwrap();
            let st = stc.borrow();
            if !require(&ui, &st, "manage_users") { return; }
            match st.db.seed_demo(&actor(&st)) {
                Ok(_) => {
                    refresh_all(&ui, &st);
                    say(&ui, st.lang, "Donnees de demonstration chargees (plans, membres, paiements, presences).", "Demo data loaded (plans, members, payments, check-ins).", "تم تحميل البيانات التجريبية (خطط، أعضاء، مدفوعات، حضور).", "Datos de demostración cargados (planes, miembros, pagos, entradas).", "Demo-Daten geladen (Tarife, Mitglieder, Zahlungen, Check-ins).", false);
                }
                Err(e) => {
                    if e.contains("not empty") {
                        say(&ui, st.lang, "La base contient deja des donnees : demonstration refusee.", "The database already has data: demo refused.", "القاعدة تحتوي بيانات بالفعل: رُفضت التجريبية.", "La base de datos ya tiene datos: demostración rechazada.", "Die Datenbank enthält bereits Daten: Demo abgelehnt.", true);
                    } else {
                        say_raw(&ui, e, true);
                    }
                }
            }
        });
    }
    {
        let stc = Rc::clone(&state);
        let weak = ui.as_weak();
        ui.on_restore_backup(move |path| {
            let ui = weak.unwrap();
            let mut st = stc.borrow_mut();
            if !require(&ui, &st, "backup_restore") { return; }
            let src = std::path::PathBuf::from(path.trim());
            if !src.exists() {
                say(&ui, st.lang, "Fichier introuvable. Verifiez le chemin.", "File not found. Check the path.", "الملف غير موجود. تحقق من المسار.", "Archivo no encontrado. Comprueba la ruta.", "Datei nicht gefunden. Prüfen Sie den Pfad.", true);
                return;
            }
            if let Err(e) = db::Db::validate_backup(&src) {
                let _ = e;
                say(&ui, st.lang, "Sauvegarde invalide : le fichier ne passe pas le contrôle d'intégrité.", "Invalid backup: the file failed the integrity check.", "نسخة احتياطية غير صالحة: فشل فحص السلامة.", "Copia no válida: falló la comprobación de integridad.", "Ungültiges Backup: Die Datei hat die Integritätsprüfung nicht bestanden.", true);
                return;
            }
            let old_email = st.user.as_ref().map(|u| u.email.clone());
            let tmp = match rusqlite::Connection::open_in_memory() {
                Ok(c) => c,
                Err(e) => { say_raw(&ui, e.to_string(), true); return; }
            };
            st.db = Db { conn: tmp };
            if let Err(e) = std::fs::copy(&src, db::Db::db_path()) {
                let _ = Db::open().map(|d| st.db = d);
                say_raw(&ui, e.to_string(), true);
                return;
            }
            match Db::open() {
                Ok(d) => st.db = d,
                Err(e) => { say_raw(&ui, e, true); return; }
            }
            st.user = old_email.and_then(|e| st.db.user_by_email(&e));
            st.selected_member_id.clear();
            st.cart.clear();
            if st.user.is_none() {
                ui.set_logged_in(false);
                ui.set_setup_needed(!st.db.has_owner());
                say(&ui, st.lang, "Sauvegarde restauree. Reconnectez-vous.", "Backup restored. Please sign in again.", "تمت استعادة النسخة الاحتياطية. يرجى تسجيل الدخول من جديد.", "Copia restaurada. Inicia sesión de nuevo.", "Backup wiederhergestellt. Bitte melden Sie sich erneut an.", false);
            } else {
                fill_settings(&ui, &st);
                refresh_all(&ui, &st);
                say(&ui, st.lang, "Sauvegarde restauree avec succes.", "Backup restored successfully.", "تمت استعادة النسخة الاحتياطية بنجاح.", "Copia de seguridad restaurada correctamente.", "Backup erfolgreich wiederhergestellt.", false);
            }
        });
    }


    // -- user administration (owner only) ----------------------------------------------------------------------------------
    {
        let stc = Rc::clone(&state);
        let weak = ui.as_weak();
        ui.on_add_user(move |name, email, password, pin, role_idx| {
            let ui = weak.unwrap();
            let st = stc.borrow();
            if !require(&ui, &st, "manage_users") {
                return;
            }
            if name.trim().is_empty() {
                say(&ui, st.lang, "Nom requis.", "Name required.", "الاسم مطلوب.", "El nombre es obligatorio.", "Name erforderlich.", true);
                return;
            }
            if email.trim().is_empty() && pin.trim().is_empty() {
                say(&ui, st.lang, "Donnez un e-mail/mot de passe ou un PIN.", "Provide an email/password or a PIN.", "قدّم بريدًا/كلمة مرور أو رمز PIN.", "Indica un correo/contraseña o un PIN.", "Geben Sie eine E-Mail/ein Passwort oder eine PIN an.", true);
                return;
            }
            if !password.is_empty() && password.len() < 4 {
                say(&ui, st.lang, "Mot de passe trop court (4+).", "Password too short (4+).", "كلمة المرور قصيرة جدًا (4+).", "Contraseña demasiado corta (4+).", "Passwort zu kurz (mind. 4+).", true);
                return;
            }
            if !pin.trim().is_empty() && pin.trim().len() < 4 {
                say(&ui, st.lang, "PIN trop court (4+).", "PIN too short (4+).", "رمز PIN قصير جدًا (4+).", "PIN demasiado corto (4+).", "PIN zu kurz (mind. 4+).", true);
                return;
            }
            if !email.trim().is_empty() && st.db.user_by_email(email.trim()).is_some() {
                say(&ui, st.lang, "Cet e-mail est déjà utilisé.", "This email is already in use.", "هذا البريد مستخدم بالفعل.", "Este correo ya está en uso.", "Diese E-Mail wird bereits verwendet.", true);
                return;
            }
            let role = if role_idx == 0 { "manager" } else { "staff" };
            let pw_hash = if password.is_empty() { String::new() } else { auth::hash_secret(&password) };
            let pin_hash = if pin.trim().is_empty() { String::new() } else { auth::hash_secret(pin.trim()) };
            match st.db.create_user(name.trim(), email.trim(), &pw_hash, role, &pin_hash) {
                Ok(_) => {
                    ui.set_us_name("".into());
                    ui.set_us_email("".into());
                    ui.set_us_pass("".into());
                    ui.set_us_pin("".into());
                    ui.set_us_role(0);
                    refresh_all(&ui, &st);
                    let role_label = i18n::pick(st.lang, "Manager", "Manager", "مدير", "Gerente", "Manager");
                    let role_label = if role == "manager" {
                        role_label
                    } else {
                        i18n::pick(st.lang, "Employé", "Staff", "موظف", "Personal", "Personal")
                    };
                    say_raw(&ui, i18n::pick(st.lang, &format!("Utilisateur créé : {} ({role_label})", name.trim()), &format!("User created: {} ({role_label})", name.trim()), &format!("تم إنشاء المستخدم: {} ({role_label})", name.trim()), &format!("Usuario creado: {} ({role_label})", name.trim()), &format!("Benutzer erstellt: {} ({role_label})", name.trim())), false);
                }
                Err(e) => say_raw(&ui, e, true),
            }
        });
    }
    {
        let stc = Rc::clone(&state);
        let weak = ui.as_weak();
        ui.on_toggle_user(move |id, active| {
            let ui = weak.unwrap();
            let st = stc.borrow();
            if !require(&ui, &st, "manage_users") {
                return;
            }
            let my_id = st.user.as_ref().map(|u| u.id.clone()).unwrap_or_default();
            if id.to_string() == my_id {
                say(&ui, st.lang, "Vous ne pouvez pas désactiver votre propre compte.", "You cannot disable your own account.", "لا يمكنك تعطيل حسابك الخاص.", "No puedes desactivar tu propia cuenta.", "Sie können Ihr eigenes Konto nicht deaktivieren.", true);
                return;
            }
            let users = st.db.list_users();
            if let Some(target) = users.iter().find(|u| u.id == id.to_string()) {
                if target.role == "owner" && !active && st.db.active_owner_count() <= 1 {
                    say(&ui, st.lang, "Dernier propriétaire actif : activation requise.", "Last active owner cannot be disabled.", "لا يمكن تعطيل آخر مالك نشط.", "El último propietario activo no puede desactivarse.", "Der letzte aktive Inhaber kann nicht deaktiviert werden.", true);
                    return;
                }
            }
            match st.db.set_user_active(&id, active) {
                Ok(()) => {
                    refresh_all(&ui, &st);
                    say(&ui, st.lang, "Statut du compte mis à jour.", "Account status updated.", "تم تحديث حالة الحساب.", "Estado de la cuenta actualizado.", "Kontostatus aktualisiert.", false);
                }
                Err(e) => say_raw(&ui, e, true),
            }
        });
    }

    // -- quick sell (one click = one sale) -----------------------------------------------------------------------------------
    {
        let stc = Rc::clone(&state);
        let weak = ui.as_weak();
        ui.on_quick_sell(move |id, method_idx| {
            let ui = weak.unwrap();
            let st = stc.borrow();
            if !require(&ui, &st, "pos") {
                return;
            }
            let found = st.db.list_products().into_iter().find(|p| p.id == id.to_string());
            let prod = match found {
                Some(p) => p,
                None => {
                    say(&ui, st.lang, "Produit introuvable.", "Product not found.", "المنتج غير موجود.", "Producto no encontrado.", "Produkt nicht gefunden.", true);
                    return;
                }
            };
            if prod.stock <= 0 {
                say_raw(&ui, i18n::pick(st.lang, &format!("Rupture de stock : {}", prod.name), &format!("Out of stock: {}", prod.name), &format!("نفدت الكمية: {}", prod.name), &format!("Sin stock: {}", prod.name), &format!("Ausverkauft: {}", prod.name)), true);
                return;
            }
            let methods = ["cash", "card", "transfer", "other"];
            let method = methods.get(method_idx.max(0) as usize).copied().unwrap_or("cash");
            let items = vec![(prod.id.clone(), prod.name.clone(), prod.price, 1)];
            match st.db.create_sale(&items, method, &actor(&st)) {
                Ok(total) => {
                    let label = money(&st, total);
                    let pname = prod.name.clone();
                    refresh_all(&ui, &st);
                    say_raw(&ui, i18n::pick(st.lang, &format!("Vendu : {pname} — {label}"), &format!("Sold: {pname} — {label}"), &format!("تم بيع {pname} — {label}"), &format!("Vendido: {pname} — {label}"), &format!("Verkauft: {pname} — {label}")), false);
                }
                Err(e) => say_raw(&ui, e, true),
            }
        });
    }

    {
        let weak = ui.as_weak();
        std::thread::spawn(move || loop {
            std::thread::sleep(std::time::Duration::from_secs(1));
            let txt = chrono::Local::now().format("%H:%M").to_string();
            let _ = weak.upgrade_in_event_loop(move |ui| {
                ui.set_clock_text(txt.into());
            });
        });
    }
    {
        std::thread::spawn(move || {
            maybe_auto_backup();
            loop {
                std::thread::sleep(std::time::Duration::from_secs(3600));
                maybe_auto_backup();
            }
        });
        let lang0 = state.borrow().lang;
        let weak = ui.as_weak();
        std::thread::spawn(move || {
            std::thread::sleep(std::time::Duration::from_secs(8));
            if let Some(v) = fetch_latest_version() {
                let cur = env!("CARGO_PKG_VERSION").to_string();
                if version_gt(&v, &cur) {
                    let msg = i18n::pick(lang0, &format!("Nouvelle version GymFlow {v} disponible — voir GitHub Releases."), &format!("New GymFlow version {v} available — see GitHub Releases."), &format!("تتوفر نسخة GymFlow جديدة {v} — اطّلع على إصدارات GitHub."), &format!("Nueva versión de GymFlow {v} disponible — consulta GitHub Releases."), &format!("Neue GymFlow-Version {v} verfügbar — siehe GitHub Releases."));
                    let _ = weak.upgrade_in_event_loop(move |ui| {
                        ui.set_status_msg(msg.into());
                        ui.set_msg_error(false);
                    });
                }
            }
        });
    }
    {
        // Opt-in anonymous crash reporting: when enabled, upload crash.log to
        // Supabase crash_reports (anon insert) at startup, then clear it.
        // State is read before spawning (Rc<RefCell<_>> is not Send).
        let log_path = db::app_data_dir().join("crash.log");
        let (on, text) = {
            let st = state.borrow();
            let on = st.db.meta_get("crash_reporting").as_deref() == Some("1");
            let text = std::fs::read_to_string(&log_path).unwrap_or_default();
            (on, text)
        };
        if on && !text.trim().is_empty() {
            std::thread::spawn(move || {
            let Some(cfg) = sync::load_cfg() else { return };
            if cfg.anon_key.is_empty() || cfg.url.is_empty() {
                return;
            }
            let payload = serde_json::json!({
                "id": uuid::Uuid::new_v4().to_string(),
                "app_version": env!("CARGO_PKG_VERSION"),
                "message": text.chars().take(8000).collect::<String>(),
                "created_at": db::now_iso(),
            });
            let client = reqwest::blocking::Client::builder()
                .timeout(std::time::Duration::from_secs(15))
                .build();
            if let Ok(client) = client {
                let url = format!("{}/rest/v1/crash_reports", cfg.url.trim_end_matches('/'));
                let resp = client
                    .post(&url)
                    .header("apikey", &cfg.anon_key)
                    .header("Authorization", format!("Bearer {}", cfg.anon_key))
                    .header("Content-Type", "application/json")
                    .header("Prefer", "return=minimal")
                    .body(payload.to_string())
                    .send();
                if let Ok(r) = resp {
                    if r.status().is_success() {
                        let _ = std::fs::write(&log_path, "");
                    }
                }
            }
            });
        }
    }

    ui.show()?;
    slint::run_event_loop()?;
    Ok(())
}

fn after_login_role_refresh(ui: &MainWindow, st: &AppState) {
    if let Some(u) = &st.user {
        let r = if u.role == "owner" {
            i18n::pick(st.lang, "Propriétaire", "Owner", "مالك", "Propietario", "Inhaber")
        } else {
            i18n::pick(st.lang, "Employé", "Staff", "موظف", "Personal", "Personal")
        };
        ui.set_user_role(r.into());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn version_ordering() {
        assert!(version_gt("1.7.0", "1.6.9"));
        assert!(version_gt("2.0.0", "1.9.9"));
        assert!(!version_gt("1.6.0", "1.6.0"));
        assert!(!version_gt("1.5.9", "1.6.0"));
        assert!(version_gt("1.6.1", "1.6.0"));
    }
}
