<p align="center">
  <img src="apps/desktop/ui/logo.png" width="128" alt="GymFlow logo">
</p>

<h1 align="center">GymFlow</h1>

<p align="center">
  <strong>Free &amp; open-source gym management software — for gyms everywhere.</strong><br>
  Windows desktop app (works 100% offline) · Member website · Optional cloud sync<br>
  Français · English · العربية · Español · Deutsch
</p>

<p align="center">
  <a href="https://github.com/userkxm00/gym/actions/workflows/ci.yml"><img src="https://img.shields.io/github/actions/workflow/status/userkxm00/gym/ci.yml?branch=main&label=CI" alt="CI status"></a>
  <a href="https://github.com/userkxm00/gym/releases"><img src="https://img.shields.io/github/v/release/userkxm00/gym?display_name=tag&sort=semver" alt="Latest release"></a>
  <a href="LICENSE"><img src="https://img.shields.io/github/license/userkxm00/gym" alt="License: MIT"></a>
  <a href="https://github.com/userkxm00/gym/releases"><img src="https://img.shields.io/github/downloads/userkxm00/gym/total" alt="Downloads"></a>
  <img src="https://img.shields.io/badge/Rust-1.75%2B-dea584?logo=rust&logoColor=black" alt="Rust 1.75+">
  <img src="https://img.shields.io/badge/platform-Windows-0EA5E9" alt="Platform: Windows">
</p>

<p align="center">
  <strong>English</strong> · <a href="README.ar.md">العربية</a> · <a href="README.zh-CN.md">简体中文</a> · <a href="README.fr.md">Français</a> · <a href="README.es.md">Español</a> · <a href="README.de.md">Deutsch</a>
</p>

<p align="center">
  <img src="assets/readme-hero.png" alt="GymFlow — gym management, reimagined" width="860">
</p>

---

## 📖 Table of contents

- [Why GymFlow?](#-why-gymflow)
- [Features](#-features)
- [Tech stack](#-tech-stack)
- [Architecture](#-architecture)
- [Quick start](#-quick-start)
- [Supabase setup (optional cloud)](#-supabase-setup-optional-cloud)
- [Website deployment (Vercel)](#-website-deployment-vercel)
- [Project structure](#-project-structure)
- [Internationalization](#-internationalization)
- [Roadmap](#-roadmap)
- [Contributing](#-contributing)
- [Security](#-security)
- [License](#-license)

## 💡 Why GymFlow?

Most gym software is expensive, closed, rented monthly, and breaks the moment
the internet goes down. **GymFlow is different:**

- **Free & open-source (MIT)** — use it, study it, modify it, ship it. Forever.
- **Offline-first** — the desktop app runs on a local SQLite database. No
  internet? No problem. The gym keeps working.
- **Your data stays yours** — optional sync goes to *your own* Supabase
  project with keys *you* control. No vendor lock-in, no monthly rent.
- **Built for the real world** — multi-language (FR/EN/AR/ES/DE), multi-branch
  chains, cash-first payments, WhatsApp reminders, barcode check-ins.
- **Modern & fast** — native Rust desktop app (no Electron), fluent UI,
  command palette, keyboard-first, animated dashboard.
- **A website your members love** — check subscriptions, see classes, book a
  trial session — in their language, on their phone.

## ✨ Features

### 🖥️ Desktop app (Windows)

| Area | Highlights |
|---|---|
| **Members** | Member cards with codes, photos, WhatsApp expiry reminders, freeze/unfreeze, printable member cards |
| **Subscriptions & plans** | Plans with duration & session packs, session enforcement at check-in, automatic renewal tracking |
| **Payments & receipts** | Record payments (cash/card/transfer/other), unique receipt numbers, printable receipts |
| **Check-in** | Scan card/barcode or type code/phone — instant validation, sessions-exhausted blocking |
| **Shop / POS** | Products, stock, one-click sales, low-stock alerts, sale history |
| **Trainers & classes** | Coach profiles, weekly class schedule with capacity |
| **Announcements** | Published to the website once sync is enabled |
| **Reports** | 6-month revenue chart, top products & plans, sales per staff member, revenue per branch |
| **Audit log** | Every sensitive action recorded (who did what, when) with a viewer page |
| **Bookings inbox** | Trial & class bookings from the website arrive here after sync |
| **Exports** | One-click CSV exports (members, payments, sales, expenses) |
| **Safety** | Daily auto-backup (keeps last 7), manual backup/restore with integrity validation, screen lock (Ctrl+L) |
| **Productivity** | Command palette (Ctrl+K), keyboard shortcuts (F1), compact/comfortable density, count-up stats with shimmer loading |
| **Multi-branch** | Chains: branches table, main + active branch per PC, members/payments tagged per branch |
| **Roles** | Owner / Manager / Staff (staff can sign in with a PIN), permission-gated actions |
| **Updates** | Startup update check + one-click download & install from GitHub Releases |
| **Cloud sync (optional)** | Outbox-based push/pull with Supabase, paginated, offline-tolerant |

### 🌐 Member website (Next.js)

- **Subscription check** — members verify remaining days by phone or card code (privacy-safe RPC)
- **Plans, coaches, schedule, news** — managed in the desktop app, synced to the web
- **Live class spots** — remaining capacity per class & date
- **Booking form** — free trial or class reservation; requests land in the desktop app's inbox
- **Photo gallery**, dark/light mode, 8 color presets + the gym's own primary color
- **Online payment button** — shown when the gym configures a payment link (Stripe Payment Links or any provider)
- **5 languages with automatic detection** + real language subpaths (`/fr`, `/en`, `/ar`, `/es`, `/de`) with RTL for Arabic
- **PWA-ready**, SEO complete (sitemap, robots, OpenGraph, JSON-LD, hreflang)
- **Privacy, Terms & Support pages** in all five languages
- Runs free on Vercel — see [DEPLOY.md](DEPLOY.md)

### ☁️ Cloud sync (optional, Supabase)

- Offline-first outbox pattern: every change is queued locally and pushed when online
- Paginated pull — large payment/attendance histories sync completely
- Row-level security: website (anon key) is read-only + insert-only bookings; the desktop (`service_role`) is the only writer with full rights
- Crash reports (opt-in, off by default) go to a dedicated table — anonymous, no member data

## 🧰 Tech stack

| Layer | Technology |
|---|---|
| Desktop app | **Rust** + **Slint 1.19** (Fluent style, software renderer), SQLite (rusqlite, bundled) |
| Security | Argon2 password/PIN hashing, OS keyring for sync credentials |
| Networking | reqwest (blocking, rustls) — Supabase REST, GitHub Releases |
| Cloud | **Supabase** (PostgreSQL, PostgREST, Auth, Storage) with RLS |
| Website | **Next.js 14** (App Router) + TypeScript, Liquid Glass design |
| Installer | NSIS (FR/EN/AR/ES), GitHub Actions (test-gated Windows releases) |

## 🏗️ Architecture

```mermaid
flowchart LR
    subgraph PC["Gym PC — Windows"]
        APP["Desktop app<br/>Rust + Slint"]
        DB[("SQLite<br/>offline-first")]
        OB[("Sync outbox")]
        APP --> DB
        APP --> OB
    end
    subgraph CLOUD["Supabase (your project)"]
        PG[("PostgreSQL<br/>+ RLS policies")]
        ST[("Storage<br/>gym-media bucket")]
    end
    subgraph WEB["Member website — Vercel"]
        SITE["Next.js site<br/>5 languages"]
    end
    OB -->|"push / pull<br/>(service_role key)"| PG
    SITE -->|"anon key: read-only<br/>+ booking inserts"| PG
    APP -->|"photos & logos"| ST
    SITE -->|"media URLs"| ST
    MEMBERS["Members' phones"] --> SITE
```

**How a booking flows:** a visitor books a trial on the website →
`trial_bookings` row (anon insert) → next desktop sync pulls it →
it appears in the **Bookings** inbox (with a badge) → staff confirm by
WhatsApp with one click.

## 🚀 Quick start

### For gym owners (no code)

1. Download **`GymFlow-Setup.exe`** from the
   [latest release](https://github.com/userkxm00/gym/releases/latest) and install it
   (or run the portable `GymFlow.exe`).
   > First launch may trigger a Windows SmartScreen warning (unsigned builds) —
   > click *More info* → *Run anyway*. Signed builds arrive once a code-signing
   > certificate is configured (CI is ready for it).
2. Create the **owner account** once (gym name, email, password).
3. Add your plans, coaches, classes, products and members. Done — everything
   works offline. Optional cloud sync is in **Settings → Supabase**;
   the full walkthrough is in [DEPLOY.md](DEPLOY.md).

Your data lives in `%LOCALAPPDATA%\GymFlow\` (`gymflow.db`, daily `backups\`,
`photos\`, `exports\`, `crash.log`). Upgrades never delete it.

### For developers

Prerequisites: **Rust stable** (via [rustup](https://rustup.rs)) and
**Node.js 18+**. The desktop app targets Windows but builds anywhere.

```bash
# Desktop app
cd apps/desktop
cargo run            # debug run
cargo test           # unit tests (CI gate — must pass)
cargo build --release

# Website (works in demo mode without any backend)
cd apps/web
npm install
npm run dev          # http://localhost:3000
npm run build
```

## ☁️ Supabase setup (optional cloud)

1. Create a project at [supabase.com](https://supabase.com).
2. In the **SQL Editor**, paste the full contents of
   [`supabase/schema.sql`](supabase/schema.sql) and click **Run**
   (tables, RLS policies, RPCs, storage bucket, seed settings).
3. Copy from **Settings → API**:
   - **Project URL** → desktop Settings + website env
   - **anon key** → website only (safe to expose, RLS-protected)
   - **service_role key** → desktop app only — **never** on the website

Then in the desktop app: **Settings → Supabase** → fill URL + keys + a
Supabase Auth email/password → *Test connection* → *Sync*. Full guide:
[DEPLOY.md](DEPLOY.md).

### Website environment (Vercel)

| Variable | Value |
|---|---|
| `NEXT_PUBLIC_SUPABASE_URL` | Your project URL |
| `NEXT_PUBLIC_SUPABASE_ANON_KEY` | The **anon** key |
| `NEXT_PUBLIC_SITE_URL` | Your public site URL (SEO/OG) |

Import the repo on Vercel with **Root Directory = `apps/web`** and deploy.
Without these variables the site runs in demo mode.

## 🗂️ Project structure

```
apps/desktop/          Rust + Slint Windows app
  src/main.rs          wiring, handlers, updates, crash reporting
  src/db.rs            SQLite source of truth (+ migrations, tests)
  src/sync.rs          Supabase outbox sync (push/pull, paginated)
  src/i18n.rs          money formatting + tr() dictionary (FR/EN/AR/ES/DE)
  ui/app.slint         the whole UI (13 pages, command palette, lock…)
  ui/icons/            35 stroke SVG icons
apps/web/              Next.js member website
  app/                 routes incl. /book, /privacy, /terms, /support
  components/          Header, Home, Plans, Schedule, BookingForm…
  lib/i18n.ts          5-language dictionary (FR/EN/AR/ES/DE)
  middleware.ts        /fr /en /ar /es /de language subpaths
supabase/schema.sql    the frozen DB contract (apply once in SQL Editor)
packaging/             NSIS installer (FR/EN/AR/ES) + icons/artwork
.github/workflows/     CI (tests + web build) and test-gated releases
DEPLOY.md              step-by-step deployment guide
```

## 🌍 Internationalization

The apps speak **Français, English, العربية, Español, Deutsch** — and the dictionary
design makes adding a language a one-file change:

- **Desktop:** every label goes through `root.tr(lang, "English key")`.
  Keys live in one match-based dictionary (`lookup()` in
  `apps/desktop/src/i18n.rs`) with a column per language. Rust-side messages
  use `pick(lang, fr, en, ar, es, de)`.
- **Website:** a typed dictionary in `lib/i18n.ts` — TypeScript refuses to
  build if a key is missing in any language.
- **Docs:** this README exists in English, العربية, 简体中文, Français,
  Español and Deutsch (see the switcher at the top).

**Want GymFlow in your language?** Open a PR adding your column — we'd love
to ship it. 🌍

## 🗺️ Roadmap

- [x] Multi-language apps (FR/EN/AR/ES) + RTL website
- [x] Key-based i18n dictionary (new language = one column)
- [x] In-app updates (download → install → restart)
- [x] Multi-branch chains + revenue-per-branch reports
- [x] Opt-in anonymous crash reporting
- [x] Online payment link on plan cards
- [ ] **Code-signing certificate** — CI is ready; needs a purchased EV cert
      (kills the SmartScreen warning for good)
- [x] Desktop RTL mirroring (Arabic: sidebar side, navigation order, label alignment)
- [x] Five UI languages — FR · EN · AR · ES · DE (more contributions welcome!)
- [x] Per-plan payment links — any provider (Stripe Payment Links, PayPal, your bank…)
- [x] Deeper PWA offline support (cached pages + offline fallback page)
- [x] Member hub (PWA): subscription, sessions left, member code, pay/renew button
- [x] **Android member app (APK)** — native installable app: QR check-in code, programs + Gym Mode, exercise library, schedule & booking, offline cache (see `apps/member`)
- [x] Workout programs per plan — written in desktop, shown in the member hub
- [x] CRM-lite: one-click booking → member conversion + win-back list (inactive 14+ days) with WhatsApp
- [x] Access control lite: check-in cooldown (anti-passback) in settings
- [x] Body-progress tracking (weight log) — desktop + member hub
- [x] Workout logging with personal records (PR) in the member hub
- [x] Gym Mode: program checklist with rest timers in the member hub
- [x] Exercise library page (muscle groups + equipment, 5 languages)
- [x] Hub engagement stats (visits last 30 days, last visit)
- [x] Class capacity in desktop — live spots-left already shows on the web schedule

## 🤝 Contributing

GymFlow is MIT-licensed and **every developer on Earth is welcome** to use
it, fork it, improve it and push improvements back. Read
[CONTRIBUTING.md](CONTRIBUTING.md) for setup and conventions, and our
[Code of Conduct](CODE_OF_CONDUCT.md) — be kind, be helpful.

Ideas, bug reports and feature requests:
[open an issue](https://github.com/userkxm00/gym/issues) using the templates.

## 🔒 Security

Found a vulnerability? Please follow [SECURITY.md](SECURITY.md) — private
reporting only, never a public issue. Gym owners: treat your `service_role`
key like a master password.

## 📄 License

Released under the **MIT License** — see [LICENSE](LICENSE).
Free for personal and commercial use, modification and distribution.

## 🙏 Acknowledgements

Built with [Rust](https://www.rust-lang.org),
[Slint](https://slint.dev), [SQLite](https://sqlite.org),
[Supabase](https://supabase.com) and [Next.js](https://nextjs.org).
Thanks to every contributor and gym owner who believes software should be
free, open and offline-friendly.

<p align="center">
  Made with ❤️ for gyms everywhere — <strong>star ⭐ the repo</strong> if GymFlow helps yours!
</p>
