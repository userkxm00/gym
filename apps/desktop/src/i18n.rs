//! Tiny FR/EN localization helpers.
//! UI labels live in Slint (ternaries on `lang`: 0 = FR, 1 = EN).
//! This module localizes Rust-side messages and formats money/dates.

/// Pick the French or English string (lang: 0 = FR, 1 = EN).
pub fn pick(lang: i32, fr: &str, en: &str) -> String {
    if lang == 1 {
        en.to_string()
    } else {
        fr.to_string()
    }
}

/// Format an amount with thousands grouping, e.g. 48200 -> "48 200 DA".
pub fn fmt_money(amount: f64, currency: &str) -> String {
    let neg = amount < 0.0;
    let v = amount.abs();
    let int_part = v.trunc() as i64;
    let cents = ((v - int_part as f64) * 100.0).round() as i64;
    let grouped = group_digits(int_part);
    let prefix = if neg { "-" } else { "" };
    if cents == 0 {
        format!("{prefix}{grouped} {currency}")
    } else {
        format!("{prefix}{grouped}.{cents:02} {currency}")
    }
}

fn group_digits(mut n: i64) -> String {
    if n == 0 {
        return "0".to_string();
    }
    let mut parts: Vec<String> = Vec::new();
    while n > 0 {
        let chunk = n % 1000;
        parts.push(format!("{chunk:03}"));
        n /= 1000;
    }
    // Most significant group must not be zero padded.
    let top = parts.pop().unwrap();
    let top = top.trim_start_matches('0');
    let top = if top.is_empty() { "0" } else { top };
    let mut s = top.to_string();
    while let Some(p) = parts.pop() {
        s.push(' ');
        s.push_str(&p);
    }
    s
}

/// Localize a plan name by UI language.
pub fn plan_name(lang: i32, name_fr: &str, name_en: &str) -> String {
    pick(lang, name_fr, name_en)
}
