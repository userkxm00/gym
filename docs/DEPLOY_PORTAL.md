# نشر موقع الزبائن

الموقع في `apps/web` (Next.js 15). يحتاج فقط إلى متغيرين للاتصال بـ Supabase.

## المتغيرات

| المتغير | من أين |
| --- | --- |
| `NEXT_PUBLIC_SUPABASE_URL` | Supabase ▸ Project Settings ▸ API |
| `NEXT_PUBLIC_SUPABASE_ANON_KEY` | نفس الصفحة (anon public) |
| `NEXT_PUBLIC_GYM_SLUG` | الإعدادات ▸ الموقع ▸ slug (مثال `atlas-gym`) |

## Vercel (الأسهل)

1. ادفع المستودع إلى GitHub.
2. <https://vercel.com/new> ← اختر المستودع.
3. **Root Directory**: `apps/web` · **Framework**: Next.js (تلقائي).
4. Environment Variables: أضف الثلاثة أعلاه (Production + Preview).
5. Deploy ← ستحصل على `https://<project>.vercel.app`.
6. ضع الرابط في التطبيق: الإعدادات ← الموقع ← «رابط الموقع المنشور».

## Netlify

```toml
# netlify.toml
[build]
  base = "apps/web"
  command = "npm run build"
  publish = ".next"

[[plugins]]
  package = "@netlify/plugin-nextjs"
```

## Cloudflare Pages

- Build command: `npm run build` · Output: `.next`
- Framework preset: Next.js (يدعم Workers/Pages بالتكامل الرسمي).

## استضافة على جهازك (شبكة محلية)

```bash
cd apps/web
npm run build && npm run start     # http://0.0.0.0:3000
```

مفيد إن أردت عرض الحالة داخل الصالة على شاشة TV بدون استضافة خارجية.
> بدون Supabase: الموقع يعرض صناديق تحميل (skeleton) لأن البيانات تُقرأ من السحابة.
> للعمل داخل الشبكة بدون إنترنت، شغّل Supabase محليًا (`supabase start`) واستخدم رابطه المحلي.

## ربط عدة صالات بنشر واحد

```
https://portal.example.com/?gym=atlas-gym
https://portal.example.com/?gym=iron-house
```

كل نادٍ له slug وثيم مستقل.

## التحقق السريع

```bash
curl -s -X POST "$NEXT_PUBLIC_SUPABASE_URL/rest/v1/rpc/portal_gym" \
  -H "apikey: $NEXT_PUBLIC_SUPABASE_ANON_KEY" \
  -H "Content-Type: application/json" \
  -d '{"p_slug":"atlas-gym"}'
```

يجب أن يعيد JSON فيه `"is_open": true/false`.
