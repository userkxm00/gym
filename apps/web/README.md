# GymFlow Website (Next.js) — member portal

Public website for one gym, linked to the same Supabase database as the
GymFlow desktop app. FR/EN (auto-detected from the visitor's browser, manual
toggle in the header). Theme color, name, hours and open/closed status come
from the linked Supabase `gym_settings` row — change them in the desktop app.

Pages: Home (live open/closed status via Realtime), My subscription check
(phone / member code -> days remaining), Plans, Coaches, Class schedule, News.

## Run locally

```bash
npm install
cp .env.example .env.local   # fill with your Supabase URL + anon key (optional: demo mode works without)
npm run dev                  # http://localhost:3000
```

Without env vars the site runs in **demo mode** with sample data.
Demo check: phone `0550000000`.

## Deploy on Vercel

1. Push this repo to GitHub.
2. vercel.com -> Add New Project -> import the repo.
3. Set **Root Directory** to `apps/web`.
4. Environment variables: `NEXT_PUBLIC_SUPABASE_URL`, `NEXT_PUBLIC_SUPABASE_ANON_KEY`.
5. Deploy. Every gym gets its own deployment + its own Supabase project.
