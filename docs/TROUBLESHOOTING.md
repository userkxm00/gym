# حل المشاكل

## بناء التطبيق المكتبي (Rust)

### `cargo: command not found`
ثبّت Rust: <https://rustup.rs> ثم أعد فتح الطرفية.

### Windows: `link.exe not found` أو `MSB6006`
ثبّت **Visual Studio Build Tools** مع حزمة «Desktop development with C++».

### Linux: `webkit2gtk-4.1` غير موجود
```bash
sudo apt update
sudo apt install libwebkit2gtk-4.1-dev build-essential curl wget file \
  libxdo-dev libssl-dev libayatana-appindicator3-dev librsvg2-dev
```

### macOS: `xcrun: error`
```bash
xcode-select --install
```

### `error: failed to download crates`
تحقق من الشبكة/البروكسي. الشركة/المدرسة قد تحجب `crates.io`.
على ويندوز: `set HTTP_PROXY=...` أو استخدم شبكة أخرى.

### أخطاء ترجمة (compile errors)
شغّل من `apps/desktop/src-tauri`:
```bash
cargo check --message-format short
```
أرسل أول 20 سطرًا من الأخطاء. الأخطاء الشائعة غالبًا بسبب إصدارات:
تأكد من Rust ≥ 1.77 (`rustup update`).

## الواجهة

### الصفحة بيضاء في المتصفح
افتح Console. غالبًا نسخة Vite خارج `apps/desktop` أو `npm install` ناقص:
```bash
cd apps/desktop && rm -rf node_modules && npm install
```

### في المتصفح البيانات لا تُحفظ بين الجلسات
طبيعي إذا مسحت بيانات الموقع (localStorage). الوضع المكتبي لا يعتمد عليه إطلاقًا.

### «الجلسة منتهية» بعد إعادة التشغيل
مقصود: الجلسة في الذاكرة فقط، أعد تسجيل الدخول.

## Supabase

### `new row violates row-level security policy`
- لم تسجّل الدخول بـ Supabase Auth (تحتاج `access_token` صالحًا).
- أو `gyms.owner_id` ليس معرّف المستخدم الحالي:
```sql
select id, owner_id from public.gyms;
select id, email from auth.users;
```

### `schema "public" ... function portal_gym does not exist`
الملف لم يُشغَّل كاملًا. أعد تشغيل `sql/gym_supabase_full.sql` في SQL Editor.

### الموقع يعرض «لم نجد هذا النادي»
- `NEXT_PUBLIC_GYM_SLUG` لا يطابق `gyms.slug`.
- أو `portal_enabled = false` (الإعدادات ← الموقع).

### زر مفتوح/مغلق لا يظهر في الموقع
- اضغط «رفع البيانات (Sync)» في التطبيق.
- تأكد أن `gyms.status_mode = 'manual'`.
- الموقع يستقصي كل 30 ثانية؛ أعد تحميل الصفحة للتأكد الفوري.

### `phone_mismatch` عند الزبون
آخر 4 أرقام من رقمه المسجّل في البرنامج يجب أن تطابق. حدّث رقمه من ملف العضو.

## البيانات

### «يوجد حساب مالك مسبقًا»
مقصود — الحساب يُنشأ مرة واحدة. إن فقدت كلمة المرور: استعادة من Supabase
أو استيراد نسخة احتياطية على جهاز نظيف.

### فقدت البيانات بعد استعادة سحابية
الاستعادة **تستبدل** المحتوى المحلي بنسخة السحابة. صدّر نسخة JSON قبلها دائمًا.
