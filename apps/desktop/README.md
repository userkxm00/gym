# GYM OS · Desktop

تطبيق سطح المكتب: React 19 + TypeScript (الواجهة) + Rust/Tauri 2 (النواة) + SQLite (التخزين).

## تشغيل الواجهة فقط (بدون Rust)

```bash
npm install
npm run dev      # http://localhost:5173 — وضع DEMO ببيانات في localStorage
```

`src/lib/api.ts` يختار تلقائيًا:

- داخل Tauri → `invoke()` أوامر Rust.
- داخل المتصفح → `src/lib/mock.ts` (نفس الـ API بالكامل).

## بناء التطبيق الحقيقي

```bash
npm run app          # tauri dev
npm run app:build    # msi / dmg / AppImage
```

مخطط SQLite: `src-tauri/src/db.rs` · الأوامر: `src-tauri/src/commands.rs`.

## بنية `src/`

```
src/
├── components/   Shell (شريط جانبي/هيدر) + مكتبة UI صغيرة
├── pages/        Dashboard, Members, Subscriptions, Checkin, Payments, Plans, Reports,
│                 Announcements, Settings, Auth (onboarding + login)
├── lib/          api.ts (الجسر), mock.ts, format.ts (تواريخ/عملة/ثيم), hooks.ts
├── store.tsx     حالة عامة (جلسة، نادي، تنبيهات، تنقّل)
└── types.ts      نماذج مطابقة لـ Rust/SQL
```

## الثيم

كل الألوان متغيرات CSS (`--accent`, `--radius`, `data-mode`) تُكتب من `applyTheme()`؛
نفس القيم تُحفظ في `gyms.theme` وتُرسل للموقع.
