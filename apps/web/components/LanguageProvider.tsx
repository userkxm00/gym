'use client';

import { createContext, useCallback, useContext, useEffect, useMemo, useState, type ReactNode } from 'react';
import { detectInitialLang, dict, type Dict, type Lang } from '@/lib/i18n';

interface LangCtx {
  lang: Lang;
  setLang: (l: Lang) => void;
  t: Dict;
}

const Ctx = createContext<LangCtx>({ lang: 'fr', setLang: () => {}, t: dict.fr });

export function useLang(): LangCtx {
  return useContext(Ctx);
}

export default function LanguageProvider({ children }: { children: ReactNode }) {
  const [lang, setLangState] = useState<Lang>('fr');

  useEffect(() => {
    setLangState(detectInitialLang());
  }, []);

  useEffect(() => {
    document.documentElement.lang = lang;
    document.documentElement.dir = lang === 'ar' ? 'rtl' : 'ltr';
  }, [lang]);

  const setLang = useCallback((l: Lang) => {
    setLangState(l);
    try {
      window.localStorage.setItem('gymflow-lang', l);
      document.cookie = `gymflow-lang=${l}; path=/; max-age=31536000; samesite=lax`;
    } catch {
      // storage unavailable (private mode) — language still switches in-memory
    }
  }, []);

  const value = useMemo<LangCtx>(() => ({ lang, setLang, t: dict[lang] }), [lang, setLang]);

  return <Ctx.Provider value={value}>{children}</Ctx.Provider>;
}
