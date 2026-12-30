<div align="center">

# 🏋️ GYM OS

**نظام إدارة صالات رياضية احترافي — مكتوب بـ Rust، يعمل كامل بدون إنترنت على جهازك،
مع ربط اختياري بـ Supabase وموقع عام لزبائنك.**

`Rust` · `Tauri 2` · `SQLite` · `React 19` · `TypeScript` · `Supabase` · `Next.js 15`

</div>

---

## ✨ ما الذي تحصل عليه؟

| الميزة | الوصف |
| --- | --- |
| 🖥️ **تطبيق مكتبي Rust** | يعمل على Windows / macOS / Linux. قاعدة بيانات SQLite محلية — لا يحتاج إنترنت أبدًا. |
| 🔐 **حساب مالك لمرة واحدة** | أول تشغيل: تسجيل صالتك + حساب المالك (كلمة المرور مشفّرة Argon2id). بعدها **تسجيل دخول فقط**، لا يوجد «إنشاء حساب» مرة ثانية. |
| 👥 **الأعضاء** | إضافة/تعديل/حذف، رمز عضوية تلقائي (`M-001`)، بحث فوري، ملف كامل لكل عضو (اشتراكات، مدفوعات، حضور). |
| 🎟️ **الاشتراكات** | عروض زمنية أو بعدد الحصص، تجديد بضغطة، تجميد/استئناف، تنبيه «ينتهي خلال 7 أيام». |
| 💰 **الصندوق** | مدفوعات نقدًا/بطاقة/تحويل، مصاريف، صافي اليوم والشهر، تصدير CSV. |
| ✅ **تسجيل الحضور** | بحث بالاسم أو رمز البطاقة + Enter (يعمل مع قارئ باركود/QR)، رفض تلقائي للاشتراكات المنتهية والمجمّدة. |
| 📊 **تقارير** | مداخيل 6 أشهر، حضور 7 أيام، توزيع العروض، متوسط دخل العضو، نسبة الاحتفاظ. |
| ☁️ **ربط Supabase** | زر واحد: أدخل رابط المشروع + anon key + بريد/كلمة مرور المالك → يُنشئ/يتصل بالقاعدة ويرفع كل شيء. |
| 🧩 **ملف SQL جاهز** | البرنامج يولّد `gym_supabase_full.sql` — الصقه في **Supabase ▸ SQL Editor** واضغط Run: كل الجداول + الحماية + دوال الموقع. |
| ♻️ **استعادة كاملة** | غيّرت الحاسوب أو أعدت تثبيت النظام؟ «لدي حساب من قبل» → بيانات Supabase (رابط + مفتاح + auth) → رجعت كل بياناتك. |
| 🌐 **موقع للزبائن** | Next.js على Vercel/Netlify/أي استضافة: حالة النادي **مفتوح/مغلق**، التوقيت الأسبوعي، الأيام المتبقية لكل مشترك، الإعلانات. |
| 🟢 **مفتاح مفتوح/مغلق** | من التطبيق (أو من الموقع للإدارة) — تتحدّث الحالة في موقع الزبائن خلال 30 ثانية. |
| 🎨 **ثيمات وألوان** | 8 ثيمات جاهزة + لون مخصص + وضع فاتح/داكن + انحناء الحواف. الثيم ينتقل للموقع تلقائيًا. |
| 🏷️ **قابل لإعادة التسمية** | اسم النادي، الشعار، العملة، المنطقة الزمنية، الأيام، الهاتف، العنوان — كل شيء قابل للتغيير. |
| 💾 **نسخ احتياطي** | تصدير/استيراد JSON لكل البيانات + ملف SQL + منطقة خطر لإعادة التصفير. |

---

## 🚀 البدء السريع

### 1) تجربة الواجهة في المتصفح (بدون Rust)

```bash
cd apps/desktop
npm install
npm run dev          # http://localhost:5173
```

> في المتصفح يعمل التطبيق بوضع **DEMO** (بيانات في localStorage) لتجربة كل الشاشات فورًا.
> في الإصدار المكتبي يستخدم Rust + SQLite مكان ذلك.

من شاشة البداية اختر **«تجربة البرنامج ببيانات جاهزة»** لترى 16 عضوًا ومدفوعات وحضورًا.

### 2) بناء التطبيق المكتبي (Rust + Tauri)

المتطلبات: [Rust](https://rustup.rs) + Node 20+ + أدوات النظام:

- **Windows**: Visual Studio Build Tools (C++ workload) + WebView2 (مثبّت في Windows 11).
- **macOS**: Xcode Command Line Tools.
- **Linux**: `sudo apt install libwebkit2gtk-4.1-dev build-essential curl wget file libssl-dev libayatana-appindicator3-dev librsvg2-dev`

```bash
npm install                       # من جذر المستودع (workspaces)
npm run app                       # وضع التطوير: نافذة Tauri + Hot Reload
npm run app:build                 # إصدار قابل للتوزيع (msi/dmg/AppImage/deb)
```

مخرجات البناء: `apps/desktop/src-tauri/target/release/bundle/`.

### 3) ربط Supabase (اختياري لكنه يفتح الموقع)

1. أنشئ مشروعًا على [supabase.com](https://supabase.com) (مجاني).
2. من **Project Settings ▸ API** انسخ `Project URL` و `anon public key`.
3. من التطبيق: **الإعدادات ▸ Supabase ▸ إنشاء ملف SQL** ثم الصق الملف في **Supabase ▸ SQL Editor ▸ Run**.
4. املأ الرابط + المفتاح + بريد/كلمة مرور المالك ← **اتصال وربط**.

> الملف الكامل موجود أيضًا في [`sql/gym_supabase_full.sql`](sql/gym_supabase_full.sql).
> سكربت Supabase ليس فيه مستخدمون — الحساب يُنشأ من التطبيق نفسه بـ Supabase Auth.

### 4) نشر موقع الزبائن

```bash
cd apps/web
npm install
cp .env.example .env.local        # ضع بيانات Supabase + slug النادي
npm run dev                       # http://localhost:3000
```

على Vercel: اربط المستودع، اختر `apps/web` كـ Root Directory، وأضف نفس متغيرات البيئة.
الدليل الكامل: [`docs/DEPLOY_PORTAL.md`](docs/DEPLOY_PORTAL.md).

---

## 🧱 بنية المشروع

```
gym/
├── apps/
│   ├── desktop/                 تطبيق سطح المكتب
│   │   ├── src/                 واجهة React + TypeScript (RTL، ثيمات)
│   │   └── src-tauri/           نواة Rust
│   │       ├── src/db.rs        مخطط SQLite + الهجرات
│   │       ├── src/repo.rs      كل استعلامات SQL
│   │       ├── src/commands.rs  أوامر Tauri (واجهة API للتطبيق)
│   │       ├── src/cloud.rs     مزامنة Supabase (Auth + PostgREST)
│   │       └── src/sqlfile.rs   ملف SQL المدمج في البرنامج
│   └── web/                     موقع الزبائن (Next.js 15)
├── sql/                         مخطط Supabase (4 أجزاء + نسخة مدمجة)
├── docs/                        التوثيق الكامل
└── tools/                       أدوات (تجميع SQL، توليد الأيقونات)
```

تفاصيل المعمارية وخوارزمية المزامنة: [`docs/ARCHITECTURE.md`](docs/ARCHITECTURE.md)

---

## 🔄 كيف تعمل المزامنة؟

- كل جدول محلي فيه `dirty` و`updated_at`. أي تعديل يعلّم الصف بـ `dirty = 1`.
- **رفع**: كل الصفوف المتسخة تُرسل إلى `POST /rest/v1/<table>?on_conflict=id` مع
  `Prefer: resolution=merge-duplicates`، ثم تُعلَّم نظيفة.
- **سحب**: `GET /rest/v1/<table>?gym_id=eq.<id>` يُطبَّق محليًا بـ `insert or replace`.
- **استعادة**: عند ربط جهاز جديد بحساب موجود، يُستبدل كل المحتوى المحلي بنسخة السحابة.
- المفاتيح: `anon key` + `access_token` من Supabase Auth. الحماية الحقيقية في **RLS**
  (كل صف مرتبط بـ `gym_id`، والوصول للمالك أو موظفيه فقط).

---

## 🛡️ الأمان

- كلمة مرور المالك: **Argon2id** محليًا، ولا تُرسل لأي مكان.
- الجلسة في الذاكرة فقط (تُغلق مع البرنامج).
- Supabase: RLS مفعّل على كل جدول + دوال `SECURITY DEFINER` فقط للموقع العام
  (`portal_gym`, `portal_member_status`, `portal_announcements`) — لا تسريب أرقام هواتف أو مدفوعات.
- التحقق من هوية الزبون في الموقع: رمز العضوية + آخر 4 أرقام من الهاتف.

---

## 🗺️ خارطة الطريق (مقترحات جاهزة للتنفيذ)

- [ ] تطبيق موبايل للزبائن (Flutter/React Native) يقرأ نفس دوال الموقع.
- [ ] إشعارات واتساب/SMS تلقائية قبل انتهاء الاشتراك (Supabase Edge Function + Cron).
- [ ] تسجيل دخول الموظفين بصلاحيات (استقبال/مدرب) عبر Supabase Auth + RLS.
- [ ] حصص جماعية وجدول أسبوعي + حجز من الموقع.
- [ ] قياسات الجسم والصور قبل/بعد لكل عضو.
- [ ] بطاقات عضوية QR قابلة للطباعة + كشك تسجيل حضور (Kiosk mode).
- [ ] فواتير PDF / طابعة حرارية.
- [ ] نسخ احتياطي سحابي مشفّر تلقائي (S3/Backblaze).
- [ ] تقارير ضريبية وتصدير Excel.
- [ ] تعدد الفروع (Multi-branch) — المخطط يدعمه بالفعل عبر `gym_id`.
- [ ] i18n كامل (عربي/فرنسي/إنجليزي).

---

## 📚 التوثيق

| الملف | المحتوى |
| --- | --- |
| [`docs/ARCHITECTURE.md`](docs/ARCHITECTURE.md) | الطبقات، نموذج البيانات، المزامنة، قرارات التصميم |
| [`docs/SUPABASE_SETUP.md`](docs/SUPABASE_SETUP.md) | دليل Supabase خطوة بخطوة + RLS + استعادة |
| [`docs/DEPLOY_PORTAL.md`](docs/DEPLOY_PORTAL.md) | نشر الموقع على Vercel/Netlify/Cloudflare |
| [`docs/FEATURES.md`](docs/FEATURES.md) | الميزات المنفذة + المقترحة بالتفصيل |
| [`docs/TROUBLESHOOTING.md`](docs/TROUBLESHOOTING.md) | مشاكل البناء والحلول |

---

## ⚠️ ملاحظة صادقة حول البناء

واجهتا React و Next.js تم بناؤهما وفحص نوعهما بنجاح داخل بيئة التطوير
(`tsc --noEmit` + `vite build` + `next build`)، وملف SQL تم تشغيله فعليًا على محرك
PostgreSQL. أما **نواة Rust فلم تُصرَّف في بيئة الإنشاء** (لا يوجد toolchain ولا وصول
إلى crates.io هناك)، لذلك:

```bash
npm run app        # أول تشغيل: cargo سيبني كل شيء ويتحمّل الاعتماديات
```

إن ظهر خطأ ترجمة، أرسله وسيُصلح فورًا — أو استعمل الـ workflow في
`.github/workflows/build.yml` الذي يبني التطبيقات الثلاثة على GitHub Actions.

---

<div align="center">

صُنع ليدير صالتك باحتراف — **GYM OS** © 2026 · MIT

</div>
