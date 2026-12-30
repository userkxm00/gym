# GymFlow — Gym Management System

Offline-first gym management for Windows, with optional Supabase cloud sync and
a public member website on Vercel. The desktop app is written in **pure Rust**
(Slint UI + SQLite + Argon2). The website is **Next.js**. Languages: **Français
+ English** (website auto-detects the visitor's browser language).

```
apps/desktop   Rust + Slint desktop app (.exe) — works 100% offline
apps/web       Next.js member website (Vercel)
supabase/      schema.sql — paste once into Supabase SQL Editor
docs/PLAN.md   full product plan (see PLAN.md at repo root)
```

## Desktop app (Windows)

```powershell
# once: install Rust MSVC toolchain from https://rustup.rs and restart PowerShell
cd apps\desktop
cargo run            # development run
cargo build --release # -> target\release\gymflow-desktop.exe
```

First launch creates the owner account (gym name + email + password) **once**;
every later launch shows sign-in only (owner password or staff PIN).
Data lives in `%LOCALAPPDATA%\GymFlow\gymflow.db` (SQLite). Optional Supabase
linking, backup export and data recovery are in **Settings** inside the app.

## Website (Vercel)

```bash
cd apps/web
npm install
npm run dev          # http://localhost:3000 (demo mode until .env is set)
```

Deploy: import the repo in Vercel with Root Directory `apps/web`, then set
`NEXT_PUBLIC_SUPABASE_URL` and `NEXT_PUBLIC_SUPABASE_ANON_KEY` (anon key only).

## Supabase setup (one time per gym)

1. Create a project at supabase.com.
2. SQL Editor -> paste `supabase/schema.sql` -> Run.
3. Settings -> API: copy Project URL + `service_role` key into the desktop
   app (Settings page), and the `anon` key into Vercel env vars.

## Features

Desktop: dashboard & charts, members, plans & subscriptions (freeze/renew),
payments with receipts, QR/code check-in, coaches & class schedule, shop/POS
with stock, expenses, announcements, staff PINs, audit log, local backups,
Supabase push/pull sync + one-click recovery after a PC wipe, gym branding
(name/logo/color/hours/currency) synced to the website, live open/closed
status pushed to the website.

Website: live open/closed badge (Realtime), opening hours, address & contact,
subscription check by phone/member code (days remaining), plans, coaches,
weekly schedule, news/offers.
