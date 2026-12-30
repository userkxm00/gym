//! Data models shared with the frontend. Every struct serialises to camelCase so
//! the TypeScript types in `src/types.ts` map 1:1 onto it.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Theme {
    pub preset: String,
    pub accent: String,
    pub mode: String,
    pub radius: i64,
    pub font: String,
}

impl Default for Theme {
    fn default() -> Self {
        Self {
            preset: "emerald".into(),
            accent: "#10b981".into(),
            mode: "dark".into(),
            radius: 16,
            font: "Cairo".into(),
        }
    }
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Gym {
    pub id: String,
    pub name: String,
    pub slug: String,
    pub logo_url: Option<String>,
    pub phone: Option<String>,
    pub address: Option<String>,
    pub city: Option<String>,
    pub country: String,
    pub timezone: String,
    pub currency: String,
    pub open_time: String,
    pub close_time: String,
    pub status_mode: String,
    pub is_open: bool,
    pub open_days: Vec<i64>,
    pub notice: Option<String>,
    pub theme: Theme,
    pub portal_enabled: bool,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Member {
    pub id: String,
    pub code: String,
    pub full_name: String,
    pub phone: Option<String>,
    pub email: Option<String>,
    pub gender: Option<String>,
    pub birth_date: Option<String>,
    pub photo_url: Option<String>,
    pub goal: Option<String>,
    pub notes: Option<String>,
    pub status: String,
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Plan {
    pub id: String,
    pub name: String,
    pub kind: String,
    pub duration_days: i64,
    pub sessions: i64,
    pub price: f64,
    pub description: Option<String>,
    pub color: String,
    pub active: bool,
    pub sort: i64,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Subscription {
    pub id: String,
    pub member_id: String,
    pub plan_id: Option<String>,
    pub plan_name: String,
    pub start_date: String,
    pub end_date: String,
    pub sessions_total: i64,
    pub sessions_left: i64,
    pub price: f64,
    pub discount: f64,
    pub paid_amount: f64,
    pub status: String,
    pub notes: Option<String>,
    pub member_name: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Payment {
    pub id: String,
    pub member_id: Option<String>,
    pub subscription_id: Option<String>,
    pub amount: f64,
    pub method: String,
    pub note: Option<String>,
    pub paid_at: String,
    pub created_by: Option<String>,
    pub member_name: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Checkin {
    pub id: String,
    pub member_id: String,
    pub at: String,
    pub source: String,
    pub member_name: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Expense {
    pub id: String,
    pub title: String,
    pub category: String,
    pub amount: f64,
    pub spent_at: String,
    pub note: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Announcement {
    pub id: String,
    pub title: String,
    pub body: String,
    pub pinned: bool,
    pub published: bool,
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Staff {
    pub id: String,
    pub full_name: String,
    pub email: Option<String>,
    pub phone: Option<String>,
    pub role: String,
    pub active: bool,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Session {
    pub user_id: String,
    pub email: String,
    pub full_name: String,
    pub role: String,
    pub gym_id: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Bootstrap {
    pub first_run: bool,
    pub session: Option<Session>,
    pub gym: Option<Gym>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MemberProfile {
    pub member: Member,
    pub subscription: Option<Subscription>,
    pub history: Vec<Subscription>,
    pub payments: Vec<Payment>,
    pub checkins: Vec<Checkin>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SeriesPoint {
    pub label: String,
    pub value: f64,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ExpiringMember {
    pub member_id: String,
    pub member_name: String,
    pub phone: Option<String>,
    pub end_date: String,
    pub days_left: i64,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PlanSlice {
    pub name: String,
    pub count: i64,
    pub color: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Stats {
    pub total_members: i64,
    pub active_members: i64,
    pub expiring7: i64,
    pub expired: i64,
    pub today_checkins: i64,
    pub month_revenue: f64,
    pub day_revenue: f64,
    pub month_expenses: f64,
    pub revenue_series: Vec<SeriesPoint>,
    pub attendance_series: Vec<SeriesPoint>,
    pub expiring_list: Vec<ExpiringMember>,
    pub recent_payments: Vec<Payment>,
    pub plan_mix: Vec<PlanSlice>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CloudConfig {
    pub url: Option<String>,
    pub anon_key: Option<String>,
    pub project_ref: Option<String>,
    pub email: Option<String>,
    pub state: String,
    pub last_sync_at: Option<String>,
    pub last_error: Option<String>,
    pub last_pull_at: Option<String>,
}

impl Default for CloudConfig {
    fn default() -> Self {
        Self {
            url: None,
            anon_key: None,
            project_ref: None,
            email: None,
            state: "offline".into(),
            last_sync_at: None,
            last_error: None,
            last_pull_at: None,
        }
    }
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CheckinResult {
    pub ok: bool,
    pub member: Option<Member>,
    pub subscription: Option<Subscription>,
    pub reason: Option<String>,
    pub days_left: Option<i64>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ImportSummary {
    pub members: i64,
    pub subscriptions: i64,
}

// ── request payloads ────────────────────────────────────────────────────────

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RegisterInput {
    pub full_name: String,
    pub gym_name: String,
    pub email: String,
    pub password: String,
    pub city: Option<String>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LoginInput {
    pub email: String,
    pub password: String,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MemberInput {
    pub id: Option<String>,
    pub code: Option<String>,
    pub full_name: String,
    pub phone: Option<String>,
    pub email: Option<String>,
    pub gender: Option<String>,
    pub birth_date: Option<String>,
    pub goal: Option<String>,
    pub notes: Option<String>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PlanInput {
    pub id: Option<String>,
    pub name: String,
    pub kind: Option<String>,
    pub duration_days: Option<i64>,
    pub sessions: Option<i64>,
    pub price: Option<f64>,
    pub description: Option<String>,
    pub color: Option<String>,
    pub active: Option<bool>,
    pub sort: Option<i64>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NewSubscriptionInput {
    pub member_id: String,
    pub plan_id: Option<String>,
    pub start_date: Option<String>,
    pub price: Option<f64>,
    pub discount: Option<f64>,
    pub method: Option<String>,
    pub note: Option<String>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PaymentInput {
    pub member_id: Option<String>,
    pub subscription_id: Option<String>,
    pub amount: f64,
    pub method: String,
    pub note: Option<String>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PaymentRange {
    pub from: Option<String>,
    pub to: Option<String>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ExpenseInput {
    pub title: String,
    pub category: Option<String>,
    pub amount: f64,
    pub spent_at: Option<String>,
    pub note: Option<String>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AnnouncementInput {
    pub id: Option<String>,
    pub title: String,
    pub body: String,
    pub pinned: Option<bool>,
    pub published: Option<bool>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct StaffInput {
    pub id: Option<String>,
    pub full_name: String,
    pub email: Option<String>,
    pub phone: Option<String>,
    pub role: Option<String>,
    pub active: Option<bool>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CloudSignInInput {
    pub url: String,
    pub anon_key: String,
    pub email: String,
    pub password: String,
    pub restore: Option<bool>,
}
