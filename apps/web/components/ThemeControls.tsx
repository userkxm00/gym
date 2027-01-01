'use client';

import { useState } from 'react';
import { useLang } from './LanguageProvider';
import { useTheme } from './ThemeProvider';
import { THEME_PRESETS } from '@/lib/theme';
import { MoonIcon, PaletteIcon, SunIcon, XIcon } from './icons';

export default function ThemeControls() {
  const { lang } = useLang();
  const { mode, toggleMode, primaryOverride, setPrimaryOverride } = useTheme();
  const [open, setOpen] = useState(false);

  const fr = lang === 'fr';
  const ar = lang === 'ar';
  const es = lang === 'es';
  const de = lang === 'de';

  return (
    <div className="theme-controls">
      <div className="theme-wrap">
        <button
          type="button"
          className="icon-btn"
          aria-label={fr ? 'Thèmes de couleurs' : ar ? 'سمات الألوان' : es ? 'Temas de color' : de ? 'Farbschemas' : 'Color themes'}
          aria-expanded={open}
          onClick={() => setOpen((v) => !v)}
        >
          <PaletteIcon size={19} />
        </button>
        {open && (
          <div className="theme-pop" role="dialog" aria-label={fr ? 'Choisir une couleur' : ar ? 'اختر لونًا' : es ? 'Elige un color' : de ? 'Farbe wählen' : 'Choose a color'}>
            <div className="theme-pop-title">{fr ? 'Thème personnalisé' : ar ? 'سمة مخصصة' : es ? 'Tema personalizado' : de ? 'Eigene Farbe' : 'Custom theme'}</div>
            <div className="swatches">
              {THEME_PRESETS.map((preset) => (
                <button
                  key={preset.value}
                  type="button"
                  className={primaryOverride === preset.value ? 'swatch active' : 'swatch'}
                  style={{ background: preset.value }}
                  title={preset.name}
                  aria-label={preset.name}
                  onClick={() => setPrimaryOverride(preset.value)}
                />
              ))}
            </div>
            <button
              type="button"
              className="theme-reset"
              onClick={() => {
                setPrimaryOverride(null);
                setOpen(false);
              }}
            >
              <XIcon size={14} /> {fr ? 'Couleur de la salle' : ar ? 'لون القاعة' : es ? 'Color del gimnasio' : de ? 'Farbe des Studios' : 'Gym color'}
            </button>
          </div>
        )}
      </div>

      <button
        type="button"
        className="icon-btn"
        aria-label={
          mode === 'dark'
            ? fr
              ? 'Passer en mode clair'
              : 'Switch to light mode'
            : fr
              ? 'Passer en mode sombre'
              : 'Switch to dark mode'
        }
        onClick={toggleMode}
      >
        {mode === 'dark' ? <SunIcon size={19} /> : <MoonIcon size={19} />}
      </button>
    </div>
  );
}
