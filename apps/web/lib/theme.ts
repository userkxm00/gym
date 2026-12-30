export interface ThemePreset {
  name: string;
  value: string;
}

/** Curated Apple-inspired accent presets (also mirrored in the desktop app). */
export const THEME_PRESETS: ThemePreset[] = [
  { name: 'Azure', value: '#0a84ff' },
  { name: 'Teal', value: '#06b6d4' },
  { name: 'Violet', value: '#7c3aed' },
  { name: 'Green', value: '#16a34a' },
  { name: 'Orange', value: '#ea580c' },
  { name: 'Pink', value: '#e11d48' },
  { name: 'Gold', value: '#d97706' },
  { name: 'Graphite', value: '#64748b' },
];
