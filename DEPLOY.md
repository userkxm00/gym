# GymFlow — Deployment Guide (v1.7)

GymFlow = Windows desktop app (offline-first SQLite) + optional Supabase cloud
sync + public Next.js website. Languages: **Français / English / العربية**.

---

## 1. Supabase (cloud database — one time)

1. Create a project at [supabase.com](https://supabase.com) (free tier is enough).
2. Open **SQL Editor**, paste the full contents of `supabase/schema.sql`, click **Run**.
   This creates all tables, row-level-security policies, the `gym-media` storage
   bucket, the booking RPCs and the seed settings row.
3. Copy your keys from **Settings → API**:
   - **Project URL** — e.g. `https://<your-ref>.supabase.co`
   - **anon key** — safe for the public website.
   - **service_role key** — secret, desktop app only. Never put it on the website.

## 2. Desktop app (Windows)

1. Install `GymFlow-Setup.exe` from GitHub Releases (or run `GymFlow.exe` directly).
2. Data lives in `%LOCALAPPDATA%\GymFlow\` (`gymflow.db`, `backups\`, `photos\`,
   `exports\`, `crash.log`, `diagnostics.txt`). Upgrades never delete it.
3. First launch: create the **owner account**. You can load demo data to explore.
4. Optional cloud: **Paramètres → Supabase** — enter the Project URL, the
   **service_role key**, the **anon key** and a Supabase Auth email/password
   (create that user in Dashboard → Authentication → Users), then *Test connection*
   and *Synchroniser*. From then on, new website bookings and announcements sync
   both ways automatically.
5. Daily auto-backups keep the last 7 copies in `backups\`. Manual backups and
   restore are in **Paramètres → Sauvegarde** (restore validates the file's
   integrity before touching your data).
6. Updates: the app checks GitHub Releases at startup and notifies you; there is
   also a manual *Check for updates* button in Settings.

## 3. Website (Vercel)

1. Import this repository on [vercel.com](https://vercel.com).
2. Set **Root Directory** to `apps/web`.
3. Environment variables:
   | Variable | Value |
   |---|---|
   | `NEXT_PUBLIC_SUPABASE_URL` | Project URL from step 1 |
   | `NEXT_PUBLIC_SUPABASE_ANON_KEY` | **anon** key (never service_role) |
   | `NEXT_PUBLIC_SITE_URL` | your public site URL (optional, improves SEO/OG) |
4. Deploy. Members can check subscriptions, see plans/coaches/schedule/news,
   and send trial/class booking requests from `/book` — those land in the
   desktop app's **Réservations** page after the next sync.
5. Content (plans, coaches, classes, announcements, hours, WhatsApp number,
   logo, photos) is managed from the desktop app and synced to Supabase.

## 3b. Android member app (APK)

`apps/member` is the native Android member app (Capacitor + the same Supabase
hub RPCs as the website): subscription status, member QR code, programs with
Gym Mode, exercise library, schedule with booking, weight + workout logs.
It includes sane defaults for the demo project; any gym can point it at its
own Supabase project from the in-app Settings screen (⚙ gear).

- **Get the APK**: download `GymFlow-Member.apk` from the GitHub Release
  assets (or the "Android GymFlow Member APK" workflow artifact), then open
  it on the phone and allow "install from unknown sources" once.
- **Pre-configure it for your gym**: add repo secrets **SUPABASE_URL** and
  **SUPABASE_ANON_KEY** (Settings → Secrets → Actions). The workflow injects
  them at build time, so members open the app and sign in directly — no
  setup screen. Without the secrets, the app falls back to the demo preview
  and the in-app Settings screen (gear icon) where the values can be typed
  once per device.
- **Link members with one scan (pairing QR)**: with a pre-configured build,
  open ⚙ Settings → the sheet shows **your gym's connection QR** (it encodes
  the Supabase URL + anon key). Print/display it at reception. Members with
  the generic APK open Settings (gear on the gate screen) → **Scan the gym
  QR** (camera) or paste the code → their phone is linked to your gym
  permanently, no per-gym build needed. The desktop app (Settings → Supabase
  tab) can generate, save and print the same QR from its own stored URL +
  anon key. Since member app v1.3.0 the QR is **encrypted** (`GYMFLOW2:`
  AES-256-GCM — only the GymFlow app can read it, so a photo of the printed
  QR leaks nothing readable) and also carries the gym's name, phone,
  WhatsApp and social links, which the member app shows on its gate screen.
  The anon key is public by design (RLS-protected); display the QR only
  inside the gym.
- **Build it yourself**: Actions → *Android GymFlow Member APK* → Run workflow,
  or locally: `cd apps/member && npm install && npm run cap:sync`, then open
  `android/` in Android Studio (JDK 17 + Android SDK 34) → Build APK.
- The APK is debug-signed for easy sideloading. A production upload key can
  be added later (Play Store).

## 4. Troubleshooting

- **App issue / crash**: open `%LOCALAPPDATA%\GymFlow\crash.log`.
- **Support bundle**: Paramètres → *Rapport de diagnostic* writes
  `diagnostics.txt` (version, DB size, integrity check, sync state).
- **Sync stuck**: verify URL/keys in Settings → Supabase, check internet,
  then *Test connection*. The outbox retries pending changes on each sync.
- **Website shows demo data**: the Vercel env vars are missing or the root
  directory is not `apps/web` — redeploy after fixing.
- **Restore refused**: the `.db` file failed the integrity check (corrupt or
  not a GymFlow backup). Pick another backup from `backups\`.

## 5. Security notes

- The desktop app is the only place holding the service_role key.
- The website uses the anon key with restrictive RLS: read-only public tables,
  insert-only bookings, and a `check_subscription` RPC that only reveals a
  member's own status.
- Change the database password in Dashboard → Settings → Database after setup
  if you shared it anywhere.
