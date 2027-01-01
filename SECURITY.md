# Security Policy

## Supported versions

Only the latest release is supported with security fixes. Please always run
the newest version from the
[Releases page](https://github.com/userkxm00/gym/releases).

| Version | Supported |
|---|---|
| Latest release | ✅ |
| Older releases | ❌ (please upgrade) |

## Reporting a vulnerability

Please **do not** open a public issue for security problems.

Use GitHub's private vulnerability reporting instead:

1. Go to the repository's **Security** tab.
2. Click **Report a vulnerability** (or open a draft advisory).

Include, if possible: what the problem is, how to reproduce it, the affected
component (desktop app / website / sync), and the impact you foresee.
We will review and respond as quickly as possible, and credit reporters in
the fix release notes (unless you prefer to stay anonymous).

## Good practices for gym owners (please read)

- The desktop app stores the Supabase **`service_role` key** — treat it like
  a master password. It must never be shared, published, or placed on the
  website. The website only ever uses the **anon key**, protected by
  row-level-security policies in `supabase/schema.sql`.
- Rotate your Supabase keys immediately if you suspect a leak
  (Dashboard → Settings → API).
- Keep regular backups (the app creates a daily auto-backup automatically)
  and the app itself updated.
- The optional anonymous crash reporting is **off by default**; crash logs
  contain only the error message and app version — no member data. Redact
  personal information before attaching logs to public issues.
