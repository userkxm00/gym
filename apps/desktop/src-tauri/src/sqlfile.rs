//! The Supabase bootstrap SQL is embedded in the binary so the app can always
//! hand the owner a ready-to-paste file, even with no internet and no repo.

pub const SQL: &str = include_str!("../../../../sql/gym_supabase_full.sql");
