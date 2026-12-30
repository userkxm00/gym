#!/usr/bin/env node
// Concatenates sql/0*.sql into sql/gym_supabase_full.sql — the single file the
// desktop app writes to disk and the file you paste in the Supabase SQL editor.
import { readFileSync, writeFileSync, readdirSync } from 'node:fs';
import { join, dirname } from 'node:path';
import { fileURLToPath } from 'node:url';

const root = join(dirname(fileURLToPath(import.meta.url)), '..');
const dir = join(root, 'sql');
const parts = readdirSync(dir).filter((f) => /^\d\d_.*\.sql$/.test(f)).sort();

const header = `-- ============================================================================
--  GYM OS · Supabase bootstrap — paste this whole file in
--  Supabase ▸ SQL Editor ▸ New query ▸ Run.
--  Generated ${new Date().toISOString()} from ${parts.join(', ')}
--  Safe to re-run (idempotent).
-- ============================================================================
`;

const body = parts
  .map((f) => `\n\n-- ───────────────────────── ${f} ─────────────────────────\n` + readFileSync(join(dir, f), 'utf8'))
  .join('');

writeFileSync(join(dir, 'gym_supabase_full.sql'), header + body);
console.log('wrote sql/gym_supabase_full.sql');
