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

use db::{Db, MemberView, User};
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

fn say(ui: &MainWindow, lang: i32, fr: &str, en: &str, error: bool) {
    ui.set_status_msg(i18n::pick(lang, fr, en).into());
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
        say(ui, st.lang, "Permission refusée pour votre rôle.", "Permission denied for your role.", true);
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
        "active" => i18n::pick(lang, "Actif", "Active"),
        "frozen" => i18n::pick(lang, "Gelé", "Frozen"),
        "expired" => i18n::pick(lang, "Expiré", "Expired"),
        _ => i18n::pick(lang, "Aucun abonnement", "No subscription"),
    }
}

fn fill_selection(ui: &MainWindow, st: &AppState) {
    if st.selected_member_id.is_empty() {
        ui.set_selected_member_name("".into());
        ui.set_sel_name("".into());
        ui.set_sel_phone("".into());
        ui.set_sel_code("".into());
        ui.set_sel_status("".into());
        ui.set_sel_plan("".into());
        ui.set_sel_end("".into());
        ui.set_sel_initial("".into());
        ui.set_sel_duration(0);
        ui.set_sel_days_left(-1);
        return;
    }
    if let Ok(m) = st.db.member_view_by_id(&st.selected_member_id) {
        ui.set_selected_member_name(m.full_name.clone().into());
        ui.set_sel_name(m.full_name.clone().into());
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
                specialty: i18n::pick(lang, &t.specialty_fr, &t.specialty_en).into(),
            })
            .collect(),
    ));
    ui.set_classes(models(
        db.list_classes()
            .iter()
            .map(|c| ClassRow {
                id: c.id.clone().into(),
                title: i18n::pick(lang, &c.title_fr, &c.title_en).into(),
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
                title: i18n::pick(lang, &a.title_fr, &a.title_en).into(),
                body: i18n::pick(lang, &a.body_fr, &a.body_en).into(),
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
        })
        .collect();
    ui.set_expiring(models(exp));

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
    ui.set_s_color(s.primary_color.clone().into());
    ui.set_s_instagram(s.instagram.clone().into());
    ui.set_s_facebook(s.facebook.clone().into());
    ui.set_s_maps(s.google_maps_url.clone().into());
    ui.set_s_language(if s.language == "en" { 1 } else { 0 });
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
                i18n::pick(st.lang, "Propriétaire", "Owner")
            } else {
                i18n::pick(st.lang, "Employé", "Staff")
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
    ui.set_page(0);
    fill_settings(ui, st);
    refresh_all(ui, st);
    if let Some(res) = try_sync(st) {
        let _ = res;
        refresh_all(ui, st);
    }
}

fn build_palette(st: &AppState, query: &str) -> Vec<PaletteItem> {
    let fr = st.lang == 0;
    let pick = |f: &str, en: &str| if fr { f.to_string() } else { en.to_string() };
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
                    say_raw(ui, format!("{} ({})", i18n::pick(st.lang, "Synchronisation terminée.", "Sync complete."), res), false);
                }
                _ => say(ui, st.lang, "Supabase n'est pas lié. Ouvrez Paramètres pour le connecter.", "Supabase is not linked. Open Settings to connect it.", true),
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
                        i18n::pick(st.lang, "Salle marquée OUVERTE — le site est à jour.", "Gym marked OPEN — website updated.")
                    } else {
                        i18n::pick(st.lang, "Salle marquée FERMÉE — le site est à jour.", "Gym marked CLOSED — website updated.")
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


fn main() -> Result<(), Box<dyn std::error::Error>> {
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
    let lang: i32 = if settings.language == "en" { 1 } else { 0 };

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
                say(&ui, st.lang, "Mot de passe trop court (4+ caractères).", "Password too short (4+ characters).", true);
                return;
            }
            if email.trim().is_empty() {
                say(&ui, st.lang, "E-mail requis.", "Email required.", true);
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
            s.language = if st.lang == 1 { "en".into() } else { "fr".into() };
            let _ = st.db.save_settings(&s);
            st.user = st.db.user_by_email(email.trim());
            drop(st);
            after_login(&ui, &stc.borrow());
            let st = stc.borrow();
            say(&ui, st.lang, "Compte propriétaire créé. Bienvenue !", "Owner account created. Welcome!", false);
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
                _ => say(&ui, st.lang, "E-mail ou mot de passe incorrect.", "Incorrect email or password.", true),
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
                None => say(&ui, st.lang, "PIN incorrect.", "Incorrect PIN.", true),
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
                    st.lang = if s.language == "en" { 1 } else { 0 };
                    ui.set_lang(st.lang);
                    drop(st);
                    after_login(&ui, &stc.borrow());
                    let st = stc.borrow();
                    say(&ui, st.lang, "Données restaurées depuis Supabase. Bienvenue !", "Data restored from Supabase. Welcome!", false);
                }
                Err(e) => say_raw(&ui, e, true),
            }
        });
    }

    // -- language -----------------------------------------------------------------------
    {
        let stc = Rc::clone(&state);
        let weak = ui.as_weak();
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
            say(&ui, st.lang, "Données actualisées.", "Data refreshed.", false);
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
                        i18n::pick(st.lang, &format!("Membre ajouté — code carte : {}", m.member_code), &format!("Member added — card code: {}", m.member_code)),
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
                say(&ui, st.lang, "Sélectionnez d'abord un membre.", "Select a member first.", true);
                return;
            }
            let id = st.selected_member_id.clone();
            match st.db.soft_delete_member(&id, &actor(&st)) {
                Ok(()) => {
                    st.selected_member_id.clear();
                    refresh_all(&ui, &st);
                    say(&ui, st.lang, "Membre supprimé.", "Member deleted.", false);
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
                say(&ui, st.lang, "Sélectionnez un membre (page Membres).", "Select a member (Members page).", true);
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
                            say(&ui, st.lang, "Abonnement créé.", "Subscription created.", false);
                        }
                        Err(e) => say_raw(&ui, e, true),
                    }
                }
                None => say(&ui, st.lang, "Aucune formule. Créez-en une page Abonnements.", "No plan yet. Create one on the Subscriptions page.", true),
            }
        });
    }
    {
        let stc = Rc::clone(&state);
        let weak = ui.as_weak();
        ui.on_add_plan(move |name_fr, name_en, price, days| {
            let ui = weak.unwrap();
            let mut st = stc.borrow_mut();
            if !require(&ui, &st, "manage_subs") { return; }
            let p = parse_amount(&price);
            let d = parse_int(&days, 30);
            match st.db.add_plan(&name_fr, &name_en, p, d, &actor(&st)) {
                Ok(_) => {
                    ui.set_np_name_fr("".into());
                    ui.set_np_name_en("".into());
                    ui.set_np_price("".into());
                    ui.set_np_days("".into());
                    refresh_all(&ui, &st);
                    say(&ui, st.lang, "Formule ajoutée.", "Plan added.", false);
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
                    say(&ui, st.lang, "Abonnement gelé.", "Subscription frozen.", false);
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
                    say(&ui, st.lang, "Abonnement réactivé (fin prolongée).", "Subscription reactivated (end extended).", false);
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
                    say(&ui, st.lang, "Nouvel abonnement créé (renouvellement).", "New subscription created (renewal).", false);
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
                say(&ui, st.lang, "Sélectionnez un membre (page Membres).", "Select a member (Members page).", true);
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
                        i18n::pick(st.lang, &format!("Paiement enregistré — reçu {receipt}"), &format!("Payment recorded — receipt {receipt}")),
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
                        i18n::pick(st.lang, &format!("Présence validée : {name}"), &format!("Checked in: {name}")),
                        false,
                    );
                }
                Err(e) => say_raw(
                    &ui,
                    i18n::pick(st.lang, "Code inconnu. Vérifiez le code ou le téléphone.", "Unknown code. Check the code or phone number."),
                    true,
                ),
            }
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
                    say(&ui, st.lang, "Coach ajouté.", "Coach added.", false);
                }
                Err(e) => say_raw(&ui, e, true),
            }
        });
    }
    {
        let stc = Rc::clone(&state);
        let weak = ui.as_weak();
        ui.on_add_class(move |title_fr, title_en, day, start, end, trainer_idx| {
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
            match st.db.add_class(&title_fr, &title_en, &tid, day as i64, &start, &end, &actor(&st)) {
                Ok(_) => {
                    ui.set_cl_title_fr("".into());
                    ui.set_cl_title_en("".into());
                    refresh_all(&ui, &st);
                    say(&ui, st.lang, "Cours ajouté au planning.", "Class added to the schedule.", false);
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
                    say(&ui, st.lang, "Produit ajouté.", "Product added.", false);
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
                    say(&ui, st.lang, "Rupture de stock.", "Out of stock.", true);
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
                say(&ui, st.lang, "Le panier est vide.", "Cart is empty.", true);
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
                        i18n::pick(st.lang, &format!("Vente enregistrée : {label}"), &format!("Sale completed: {label}")),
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
                    say(&ui, st.lang, "Dépense enregistrée.", "Expense recorded.", false);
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
                        Some(r) => say_raw(&ui, format!("{} ({})", i18n::pick(st.lang, "Annonce créée et synchronisée.", "Announcement created and synced."), r), false),
                        None => say(&ui, st.lang, "Annonce créée (liez Supabase pour la publier sur le site).", "Announcement created (link Supabase to publish it on the website).", false),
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
                    say(&ui, st.lang, "Statut de publication mis à jour.", "Publish status updated.", false);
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
            s.language = if ui.get_s_language() == 1 { "en".into() } else { "fr".into() };
            s.updated_by_email = actor(&st);
            match st.db.save_settings(&s) {
                Ok(()) => {
                    let synced = try_sync(&st);
                    refresh_all(&ui, &st);
                    match synced {
                        Some(r) => say_raw(&ui, format!("{} ({})", i18n::pick(st.lang, "Paramètres enregistrés et synchronisés.", "Settings saved and synced."), r), false),
                        None => say(&ui, st.lang, "Paramètres enregistrés (local).", "Settings saved (local).", false),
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
                        i18n::pick(st.lang, "Salle marquée OUVERTE — le site est à jour.", "Gym marked OPEN — website updated.")
                    } else {
                        i18n::pick(st.lang, "Salle marquée FERMÉE — le site est à jour.", "Gym marked CLOSED — website updated.")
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
                    ui.set_sb_status(i18n::pick(st.lang, "Connexion réussie.", "Connection successful.").into());
                    say(&ui, st.lang, "Connexion Supabase OK.", "Supabase connection OK.", false);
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
                        format!("{} ({})", i18n::pick(st.lang, "Supabase lié et synchronisé.", "Supabase linked and synced."), res),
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
                        format!("{} ({})", i18n::pick(st.lang, "Synchronisation terminée.", "Sync complete."), res),
                        false,
                    );
                }
                _ => say(
                    &ui,
                    st.lang,
                    "Supabase n'est pas lié. Ouvrez Paramètres pour le connecter.",
                    "Supabase is not linked. Open Settings to connect it.",
                    true,
                ),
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
                say(&ui, st.lang, "PIN trop court (4+ chiffres).", "PIN too short (4+ digits).", true);
                return;
            }
            let hash = auth::hash_secret(&pin);
            match st.db.create_user(name.trim(), "", "", "staff", &hash) {
                Ok(_) => {
                    ui.set_st_name("".into());
                    ui.set_st_pin("".into());
                    say(&ui, st.lang, "Employé ajouté. Il pourra se connecter par PIN.", "Staff added. They can now sign in with their PIN.", false);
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
                    say_raw(&ui, i18n::pick(st.lang, &format!("Sauvegarde créée : {p}"), &format!("Backup created: {p}")), false);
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
                        Ok(path) => say_raw(&ui, i18n::pick(st.lang, &format!("Recu {} pret a imprimer : {}", pay.receipt_no, path.display()), &format!("Receipt {} ready to print: {}", pay.receipt_no, path.display())), false),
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
                say(&ui, st.lang, "Selectionnez d'abord un membre.", "Select a member first.", true);
                return;
            }
            match st.db.member_view_by_id(&st.selected_member_id) {
                Ok(m) => {
                    let s = st.db.get_settings();
                    let plan = i18n::plan_name(st.lang, &m.plan_fr, &m.plan_en);
                    match print::member_card_html(&s.name, &s.primary_color, &m.full_name, &m.member_code, &m.phone, &plan, &m.end_date) {
                        Ok(path) => say_raw(&ui, i18n::pick(st.lang, &format!("Carte membre prete a imprimer : {}", path.display()), &format!("Member card ready to print: {}", path.display())), false),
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
                    say(&ui, st.lang, "Donnees de demonstration chargees (plans, membres, paiements, presences).", "Demo data loaded (plans, members, payments, check-ins).", false);
                }
                Err(e) => {
                    if e.contains("not empty") {
                        say(&ui, st.lang, "La base contient deja des donnees : demonstration refusee.", "The database already has data: demo refused.", true);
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
                say(&ui, st.lang, "Fichier introuvable. Verifiez le chemin.", "File not found. Check the path.", true);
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
                say(&ui, st.lang, "Sauvegarde restauree. Reconnectez-vous.", "Backup restored. Please sign in again.", false);
            } else {
                fill_settings(&ui, &st);
                refresh_all(&ui, &st);
                say(&ui, st.lang, "Sauvegarde restauree avec succes.", "Backup restored successfully.", false);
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
                say(&ui, st.lang, "Nom requis.", "Name required.", true);
                return;
            }
            if email.trim().is_empty() && pin.trim().is_empty() {
                say(&ui, st.lang, "Donnez un e-mail/mot de passe ou un PIN.", "Provide an email/password or a PIN.", true);
                return;
            }
            if !password.is_empty() && password.len() < 4 {
                say(&ui, st.lang, "Mot de passe trop court (4+).", "Password too short (4+).", true);
                return;
            }
            if !pin.trim().is_empty() && pin.trim().len() < 4 {
                say(&ui, st.lang, "PIN trop court (4+).", "PIN too short (4+).", true);
                return;
            }
            if !email.trim().is_empty() && st.db.user_by_email(email.trim()).is_some() {
                say(&ui, st.lang, "Cet e-mail est déjà utilisé.", "This email is already in use.", true);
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
                    let role_label = i18n::pick(st.lang, "Manager", "Manager");
                    let role_label = if role == "manager" {
                        role_label
                    } else {
                        i18n::pick(st.lang, "Employé", "Staff")
                    };
                    say_raw(&ui, i18n::pick(st.lang, &format!("Utilisateur créé : {} ({role_label})", name.trim()), &format!("User created: {} ({role_label})", name.trim())), false);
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
                say(&ui, st.lang, "Vous ne pouvez pas désactiver votre propre compte.", "You cannot disable your own account.", true);
                return;
            }
            let users = st.db.list_users();
            if let Some(target) = users.iter().find(|u| u.id == id.to_string()) {
                if target.role == "owner" && !active && st.db.active_owner_count() <= 1 {
                    say(&ui, st.lang, "Dernier propriétaire actif : activation requise.", "Last active owner cannot be disabled.", true);
                    return;
                }
            }
            match st.db.set_user_active(&id, active) {
                Ok(()) => {
                    refresh_all(&ui, &st);
                    say(&ui, st.lang, "Statut du compte mis à jour.", "Account status updated.", false);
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
                    say(&ui, st.lang, "Produit introuvable.", "Product not found.", true);
                    return;
                }
            };
            if prod.stock <= 0 {
                say_raw(&ui, i18n::pick(st.lang, &format!("Rupture de stock : {}", prod.name), &format!("Out of stock: {}", prod.name)), true);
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
                    say_raw(&ui, i18n::pick(st.lang, &format!("Vendu : {pname} — {label}"), &format!("Sold: {pname} — {label}")), false);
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
    ui.show()?;
    slint::run_event_loop()?;
    Ok(())
}

fn after_login_role_refresh(ui: &MainWindow, st: &AppState) {
    if let Some(u) = &st.user {
        let r = if u.role == "owner" {
            i18n::pick(st.lang, "Propriétaire", "Owner")
        } else {
            i18n::pick(st.lang, "Employé", "Staff")
        };
        ui.set_user_role(r.into());
    }
}
