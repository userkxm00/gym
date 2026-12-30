# GymFlow Desktop — pure Rust + Slint + SQLite

Complete offline-first gym management app for Windows. No webview: the whole
UI is native Slint, the logic/core is Rust, storage is SQLite.

## Build & run (Windows, PowerShell)

```powershell
# 1) Install the Rust MSVC toolchain once: https://rustup.rs (then reopen PowerShell)
#    If the linker is missing: install "Visual Studio Build Tools" with
#    "Desktop development with C++".
rustc --version

# 2) Run / build
cd apps\desktop
cargo run                      # development
cargo build --release          # -> target\release\gymflow-desktop.exe
```

The release `.exe` is portable. For a setup wizard installer (NSIS/MSI) use
`cargo install cargo-bundle` then `cargo bundle --release` (bundle metadata is
declared in `Cargo.toml`), or wrap the exe with NSIS — data always stays in
`%LOCALAPPDATA%\GymFlow\`, never in the install folder.

## First launch

1. Setup screen (once): gym name + owner email + password -> creates the owner.
2. Every later launch: sign-in only (owner password, or staff PIN created in
   Settings). There is deliberately **no register button** afterwards.
3. "I already have an account" (recovery): enter Supabase URL + service_role
   key + your Supabase credentials -> the local database is rebuilt from the
   cloud (after a format / new PC).

## What's inside

| Area | Implementation |
|---|---|
| UI | `ui/app.slint` — aqua-glass design, SVG icons (`ui/icons/`), FR/EN toggle |
| Core | `src/main.rs` wiring, `src/db.rs` SQLite + domain services + stats |
| Auth | `src/auth.rs` Argon2id owner passwords & staff PINs |
| Sync | `src/sync.rs` Supabase PostgREST push (outbox) + pull, OS key vault |
| i18n | `src/i18n.rs` FR/EN messages & money formatting |

Pages: Dashboard (revenue/active/expiring/check-ins, 7-day chart, open/close
toggle), Members (search, card code, delete), Subscriptions (create, freeze
with automatic end-date extension, reactivate, renew), Payments (receipt
numbers), Attendance (code/phone check-in), Coaches & Classes, Shop POS with
stock, Expenses, Announcements (publish to website), Settings (gym profile,
hours, currency, color, Supabase wizard, staff PINs, local backup export).

Everything works offline. Supabase is only used for sync/recovery/website data.
