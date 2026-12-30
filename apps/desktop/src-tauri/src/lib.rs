//! GYM OS — offline-first gym management desktop application.
//!
//! Layers:
//!   db.rs        SQLite schema + helpers
//!   repo.rs      every SQL statement
//!   commands.rs  Tauri commands (the API the React UI calls)
//!   cloud.rs     optional Supabase sync (Auth + PostgREST)
//!   sqlfile.rs   embedded Supabase bootstrap SQL

mod cloud;
mod commands;
mod db;
mod models;
mod repo;
mod security;
mod sqlfile;

use commands::AppState;
use std::sync::Mutex;
use tauri::Manager;

pub fn run() {
    tauri::Builder::default()
        .setup(|app| {
            let dir = app
                .path()
                .app_data_dir()
                .unwrap_or_else(|_| std::path::PathBuf::from("."));
            std::fs::create_dir_all(&dir).ok();

            let db_path = dir.join("gymos.db");
            let conn = db::open(&db_path)?;
            app.manage(AppState {
                conn: Mutex::new(conn),
                session: Mutex::new(None),
                data_dir: dir,
            });
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            // auth & bootstrap
            commands::bootstrap,
            commands::register_owner,
            commands::login,
            commands::logout,
            commands::reset_all,
            commands::load_demo,
            // gym
            commands::update_gym,
            commands::set_open,
            commands::change_theme,
            // members
            commands::list_members,
            commands::save_member,
            commands::delete_member,
            commands::member_profile,
            // plans
            commands::list_plans,
            commands::save_plan,
            commands::delete_plan,
            // subscriptions
            commands::list_subscriptions,
            commands::create_subscription,
            commands::set_subscription_status,
            // money
            commands::list_payments,
            commands::add_payment,
            commands::list_expenses,
            commands::add_expense,
            commands::delete_expense,
            // attendance
            commands::list_checkins,
            commands::check_in,
            // content
            commands::list_announcements,
            commands::save_announcement,
            commands::delete_announcement,
            commands::list_staff,
            commands::save_staff,
            commands::delete_staff,
            // analytics
            commands::stats,
            // files & backup
            commands::backup_export,
            commands::backup_import,
            commands::write_sql_file,
            // cloud
            commands::cloud_status,
            commands::cloud_sign_in,
            commands::cloud_push,
            commands::cloud_pull,
            commands::cloud_disconnect,
        ])
        .run(tauri::generate_context!())
        .expect("error while running GYM OS");
}
