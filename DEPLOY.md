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
