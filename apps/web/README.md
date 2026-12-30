# GYM OS · Customer Portal

Next.js 15 (App Router) — الموقع العام لزبائن الصالة.

- يقرأ البيانات من Supabase عبر دوال `portal_*` فقط (anon key).
- يعرض: حالة مفتوح/مغلق، التوقيت الأسبوعي، الأيام المتبقية للاشتراك، الحصص، الإعلانات.
- يستقصي كل 30 ثانية لتظهر حالة الفتح فورًا.

```bash
npm install
cp .env.example .env.local
npm run dev        # http://localhost:3000
```

المتغيرات: `NEXT_PUBLIC_SUPABASE_URL`, `NEXT_PUBLIC_SUPABASE_ANON_KEY`, `NEXT_PUBLIC_GYM_SLUG`
(أو `?gym=slug` في الرابط).

النشر: [`../../docs/DEPLOY_PORTAL.md`](../../docs/DEPLOY_PORTAL.md).
