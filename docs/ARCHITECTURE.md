# المعمارية

## نظرة عامة

```
┌──────────────────────── جهاز المالك (Offline) ────────────────────────┐
│  React 19 + TS  ──invoke()──▶  Tauri v2 (Rust)  ──rusqlite──▶  SQLite │
│        ▲                            │                                  │
│        └──────── events ────────────┘                                  │
└─────────────────────────────────────┼──────────────────────────────────┘
                                      │ HTTPS (اختياري)
                                      ▼
                        ┌─────────── Supabase ───────────┐
                        │ Auth (email/password)          │
                        │ Postgres + RLS (10 جداول)      │
                        │ RPC: portal_* (anon)           │
                        └───────────────┬────────────────┘
                                        │ anon key + RPC
                                        ▼
                        ┌──── موقع الزبائن (Next.js) ────┐
                        │ حالة الفتح · الأيام المتبقية  │
                        │ الإعلانات · التوقيت الأسبوعي  │
                        └────────────────────────────────┘
```

**المبدأ:** المصدر الأول للبيانات هو الجهاز. السحابة مرآة اختيارية. الموقع يقرأ السحابة فقط
(قراءة فقط عبر دوال آمنة)، والكتابة الوحيدة منه هي زر مفتوح/مغلق للمالك.

## طبقات التطبيق المكتبي

| ملف | المسؤولية |
| --- | --- |
| `src-tauri/src/db.rs` | فتح SQLite، المخطط الكامل، `meta` (إعدادات + مفاتيح سحابية)، دوال وقت/تواريخ |
| `src-tauri/src/models.rs` | Structs تُسلسَل camelCase لتطابق `src/types.ts` |
| `src-tauri/src/repo.rs` | كل SQL: CRUD + الإحصاءات |
| `src-tauri/src/security.rs` | Argon2id، تحقق كلمة المرور، slugify |
| `src-tauri/src/commands.rs` | 35+ أمر Tauri + التحقق من الجلسة |
| `src-tauri/src/cloud.rs` | Supabase Auth + PostgREST push/pull + تحويل الأنواع |
| `src-tauri/src/sqlfile.rs` | `include_str!` لملف SQL المدمج |
| `src/lib/api.ts` | واجهة API واحدة: Tauri في المكتب، DEMO في المتصفح |
| `src/lib/mock.ts` | باكند عرض تجريبي كامل (localStorage) بنفس الواجهة |

## نموذج البيانات (نفسه في SQLite و Postgres)

```
gyms ─┬─< plans
      ├─< members ─┬─< subscriptions ──< payments
      │            ├─< checkins
      │            └──< payments
      ├─< expenses
      ├─< announcements
      └─< staff
audit_log (Postgres فقط حالياً)
```

- كل المعرّفات `uuid` نصية.
- كل التواريخ `ISO-8601` (UTC) — والعرض بالتوقيت المحلي.
- حذف ناعم (`deleted_at`) حتى تنتقل الحذوفات إلى السحابة.
- `dirty` عمود محلي فقط (لا يُرسل).

## المزامنة

1. **تعليم**: أي عملية كتابة تضع `dirty = 1` و`updated_at = now()`.
2. **رفع** (`cloud_push`):
   - يجمع صفوف `dirty = 1` لكل جدول بالترتيب الأبوي.
   - `POST /rest/v1/<table>?on_conflict=id` + `Prefer: resolution=merge-duplicates`.
   - يعلّم الصفوف نظيفة عند النجاح فقط.
3. **سحب** (`cloud_pull`): `GET ...?gym_id=eq.<id>` ثم `insert or replace`.
4. **استعادة** (`cloud_sign_in` مع وجود نادٍ سحابي): مسح المحلي ثم سحب كامل + إنشاء حساب
   دخول محلي.
5. **تحويل الأنواع**: `0/1` → `boolean`، `open_days` نص CSV ↔ `smallint[]`،
   `theme` نص JSON ↔ `jsonb`.

**التعارضات:** آخر كتابة تفوز (`updated_at`). للمزامنة الحقيقية عالية التزامن يُقترح
مقارنة `rev`/الطوابع الزمنية أثناء السحب، أو تحويل الكتابة إلى RPC مع قفل صف.

## الأمان

- **محليًا**: كلمة المرور Argon2id + Salt عشوائي. الجلسة في الذاكرة. لا مفاتيح على القرص
  إلا ما تحتاجه المزامنة (`meta`)، ويمكن فصل الاتصال لمحوها.
- **سحابيًا**: RLS على كل جدول عبر `is_gym_staff(gym_id)` (SECURITY DEFINER، بلا تكرار).
- **الموقع**: `anon` لا يرى جداول، فقط 3 دوال `SECURITY DEFINER`:
  - `portal_gym(slug)` — بيانات عامة للنادي + حالة الفتح + الثيم.
  - `portal_member_status(slug, code, phone_last4)` — لا يعيد الاسم الكامل إلا بعد مطابقة
    آخر 4 أرقام.
  - `portal_announcements(slug)`.

## موقع الزبائن

- Next.js 15 App Router، مكوّن عميل واحد `Portal.tsx` يستقصي كل 30 ثانية عبر `setInterval`.
- الثيم يأتي من `gyms.theme` → CSS variables فورية (لون، انحناء، وضع فاتح/داكن).
- `?gym=slug` يسمح باستخدام نشر واحد لعدة صالات.

## قرارات التصميم

| القرار | السبب |
| --- | --- |
| SQLite بدل ملفات JSON | استعلامات وتقارير سريعة + معاملات |
| أوامر Tauri رقيقة + `repo.rs` | سهولة الاختبار ومنع تكرار SQL |
| واجهة `Api` واحدة (Tauri/Demo) | تطوير الواجهة في المتصفح دون Rust |
| عرض الموقع عبر RPC فقط | أصغر سطح هجوم ممكن لـ anon |
| لا تبعية على مكتبات ثقيلة للواجهة | حجم صغير، إقلاع سريع، работа أوفلاين |
