import { NextResponse } from 'next/server';
import type { NextRequest } from 'next/server';

// Language subpaths: /fr/plans, /en/plans, /ar/plans, /es/plans are rewritten
// to the canonical routes, and the choice is stored in a cookie so the
// client-side language provider starts in the matching language.
const LANGS = ['fr', 'en', 'ar', 'es', 'de'];

export function middleware(req: NextRequest) {
  const { pathname } = req.nextUrl;
  const seg = pathname.split('/')[1];
  if (!LANGS.includes(seg)) return NextResponse.next();
  const rest = pathname.slice(seg.length + 1);
  const url = req.nextUrl.clone();
  url.pathname = rest === '' ? '/' : rest;
  const res = NextResponse.rewrite(url);
  res.cookies.set('gymflow-lang', seg, { path: '/', maxAge: 31536000, sameSite: 'lax' });
  return res;
}

export const config = {
  matcher: ['/((?!_next/|api/|.*\\..*).*)'],
};
