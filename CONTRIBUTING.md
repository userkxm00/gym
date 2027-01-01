# Contributing to GymFlow

Thanks for helping make GymFlow better! Contributions of code, translations,
documentation, bug reports and ideas are all welcome — from anywhere in the
world. This project is **MIT-licensed**: you may use, modify and extend it
freely, including commercially.

## Ways to contribute

- **Code** — fix bugs, add features (see the roadmap in the README).
- **Translations** — the app speaks Français / English / العربية / Español.
  Adding another language is easy (see *Internationalization* below) —
  pull requests for new languages are especially welcome!
- **Documentation** — tutorials, screenshots, translations of the README.
- **Bug reports & ideas** — open an issue with details and steps to reproduce.

## Development setup

### Desktop app (Rust + Slint)

Prerequisites: [Rust](https://rustup.rs) (stable) — the app targets Windows
(MSVC toolchain recommended), but it also builds on Linux/macOS for
development.

```bash
cd apps/desktop
cargo run        # debug run (data stored in %LOCALAPPDATA%\GymFlow on Windows)
cargo test       # unit tests — must pass (CI blocks releases otherwise)
cargo fmt        # format before committing
```

### Website (Next.js)

Prerequisites: Node.js 18+.

```bash
cd apps/web
npm install
npm run dev      # http://localhost:3000 (demo mode works without Supabase)
npm run build    # must pass before opening a PR
```

Optional environment (`.env.local`): `NEXT_PUBLIC_SUPABASE_URL`,
`NEXT_PUBLIC_SUPABASE_ANON_KEY`, `NEXT_PUBLIC_SITE_URL`.
**Never** put the Supabase `service_role` key in the website — it belongs
only on the gym's PC, inside the desktop app settings.

## Pull request process

1. Fork the repo and create a branch from `main`
   (`fix/…`, `feat/…`, `docs/…`, `i18n/…`).
2. Keep PRs focused on one change; describe what and why.
3. Before pushing:
   - `cargo test` passes (desktop).
   - `npm run build` passes (website).
   - `cargo fmt` applied.
4. Open the PR against `main` and fill in the template checklist.

## Project conventions

- **Database contract is frozen**: `supabase/schema.sql` is the contract
  between the desktop app, the cloud and the website. Changes must be
  *additive* (new tables/columns, never rename or drop). Local SQLite
  migrations go in `migrate()` in `db.rs`; keep `columns()` whitelists in
  `sync.rs` in sync with `schema.sql`.
- **Internationalization**: every user-visible string must exist in all
  four languages.
  - Desktop (Slint): use `root.tr(root.lang, "English key")` — keys live in
    the `lookup()` dictionary in `apps/desktop/src/i18n.rs` (one match arm
    per key, with FR/EN/AR/ES columns). Rust-side messages use
    `i18n::pick(lang, fr, en, ar, es)` / `say(..., fr, en, ar, es, err)`.
  - Website: add the key to **all four** dictionaries in
    `apps/web/lib/i18n.ts` (TypeScript enforces completeness).
  - Adding a whole new language: desktop = add a `lang` arm + column in the
    dictionary and `pick()`; website = add a fifth dictionary. PRs welcome!
- **Security**: never commit API keys, certificates or `.env` files. If you
  find a vulnerability, follow `SECURITY.md` instead of opening an issue.
- **Style**: idiomatic Rust, `cargo fmt`; TypeScript/React as in the
  existing codebase; comments in English are preferred.

## Questions?

Open a [Discussion](https://github.com/userkxm00/gym/discussions) or an
issue. Everyone is welcome here — see our `CODE_OF_CONDUCT.md`.
