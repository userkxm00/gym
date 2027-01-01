## Summary

<!-- What does this PR change, and why? -->

## Changes

<!-- Bullet list of the main changes -->

## Checklist

- [ ] `cargo test` passes (desktop)
- [ ] `npm run build` passes (website)
- [ ] New user-visible strings are translated in **all 4 languages** (FR/EN/AR/ES) via `tr()`/`pick()` (desktop) and `lib/i18n.ts` (website)
- [ ] Database changes are additive and mirrored in `supabase/schema.sql`, `db.rs` (`SCHEMA`/`migrate()`) and `sync.rs` (`columns()`)
- [ ] No secrets, API keys or certificates are committed
- [ ] Documentation updated if needed (README / DEPLOY.md / CONTRIBUTING.md)
