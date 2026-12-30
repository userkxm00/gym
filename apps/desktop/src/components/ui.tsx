import { useEffect, useRef, useState } from 'react';
import type { ButtonHTMLAttributes, CSSProperties, InputHTMLAttributes, ReactNode, Ref, SelectHTMLAttributes, TextareaHTMLAttributes } from 'react';
import { Check, Info, TriangleAlert, X } from 'lucide-react';
import { avatarHue, initials } from '../lib/format';
import { useApp } from '../store';

/* ─────────────────────────────────────────────────────────────── primitives */
type Variant = 'primary' | 'ghost' | 'danger' | 'plain';

export function Button({
  variant = 'ghost', size = 'md', icon, children, className = '', ...rest
}: ButtonHTMLAttributes<HTMLButtonElement> & { variant?: Variant; size?: 'sm' | 'md'; icon?: ReactNode }) {
  const cls = variant === 'primary' ? 'btn-primary' : variant === 'danger' ? 'btn-danger' : variant === 'plain' ? '' : 'btn-ghost';
  return (
    <button className={`btn ${cls} ${size === 'sm' ? 'btn-sm' : ''} ${className}`} {...rest}>
      {icon}
      {children}
    </button>
  );
}

export function Card({ children, className = '', hover = false, style }: {
  children: ReactNode; className?: string; hover?: boolean; style?: CSSProperties;
}) {
  return <div className={`card ${hover ? 'card-hover' : ''} ${className}`} style={style}>{children}</div>;
}

export function PageHeader({ title, subtitle, actions }: { title: string; subtitle?: string; actions?: ReactNode }) {
  return (
    <div className="mb-6 flex flex-wrap items-end justify-between gap-3">
      <div>
        <h1 className="text-[1.55rem] font-bold tracking-tight">{title}</h1>
        {subtitle && <p className="mt-1 text-sm text-muted">{subtitle}</p>}
      </div>
      {actions && <div className="flex flex-wrap items-center gap-2">{actions}</div>}
    </div>
  );
}

export function Field({ label, hint, children, className = '' }: { label: string; hint?: string; children: ReactNode; className?: string }) {
  return (
    <label className={`block ${className}`}>
      <span className="mb-1.5 block text-[.78rem] font-semibold text-muted">{label}</span>
      {children}
      {hint && <span className="mt-1 block text-[.7rem] text-muted/80">{hint}</span>}
    </label>
  );
}

export function Input(props: InputHTMLAttributes<HTMLInputElement> & { ref?: Ref<HTMLInputElement> }) {
  return <input {...props} className={`input ${props.className ?? ''}`} />;
}

export function Textarea(props: TextareaHTMLAttributes<HTMLTextAreaElement>) {
  return <textarea {...props} className={`textarea ${props.className ?? ''}`} />;
}

export function Select({ children, ...props }: SelectHTMLAttributes<HTMLSelectElement>) {
  return (
    <div className="relative">
      <select {...props} className={`select ${props.className ?? ''}`}>{children}</select>
      <span className="pointer-events-none absolute inset-y-0 end-3 flex items-center text-muted">▾</span>
    </div>
  );
}

export function Switch({ checked, onChange, label }: { checked: boolean; onChange: (v: boolean) => void; label?: string }) {
  return (
    <button
      type="button"
      role="switch"
      aria-checked={checked}
      aria-label={label}
      onClick={() => onChange(!checked)}
      className="relative h-6 w-11 shrink-0 rounded-full border transition-colors"
      style={{
        background: checked ? 'var(--accent)' : 'var(--panel-2)',
        borderColor: checked ? 'var(--accent)' : 'var(--border)',
      }}
    >
      <span
        className="absolute top-0.5 h-4.5 w-4.5 rounded-full transition-all"
        style={{
          insetInlineStart: checked ? '1.35rem' : '.18rem',
          height: '1.125rem',
          width: '1.125rem',
          background: checked ? 'var(--accent-ink)' : 'var(--muted)',
        }}
      />
    </button>
  );
}

/* ─────────────────────────────────────────────────────────────────── badges */
export function Badge({ children, tone = 'neutral' }: { children: ReactNode; tone?: 'neutral' | 'good' | 'warn' | 'bad' | 'info' | 'accent' }) {
  const tones: Record<string, string> = {
    neutral: 'text-muted',
    good: 'text-emerald-300 border-emerald-500/30 bg-emerald-500/10',
    warn: 'text-amber-300 border-amber-500/30 bg-amber-500/10',
    bad: 'text-rose-300 border-rose-500/30 bg-rose-500/10',
    info: 'text-sky-300 border-sky-500/30 bg-sky-500/10',
    accent: 'text-[var(--accent)] border-[color-mix(in_oklab,var(--accent)_35%,transparent)] bg-[color-mix(in_oklab,var(--accent)_12%,transparent)]',
  };
  return <span className={`chip ${tones[tone]}`}>{children}</span>;
}

export function Avatar({ name, url, size = 38 }: { name: string; url?: string | null; size?: number }) {
  const hue = avatarHue(name);
  return url ? (
    <img src={url} alt={name} className="shrink-0 rounded-full object-cover" style={{ width: size, height: size }} />
  ) : (
    <span
      className="grid shrink-0 place-items-center rounded-full font-bold"
      style={{
        width: size, height: size, fontSize: size * 0.34,
        background: `color-mix(in oklab, hsl(${hue} 70% 50%) 20%, var(--panel-2))`,
        color: `hsl(${hue} 75% 72%)`,
        border: `1px solid color-mix(in oklab, hsl(${hue} 70% 50%) 28%, transparent)`,
      }}
    >
      {initials(name)}
    </span>
  );
}

/* ─────────────────────────────────────────────────────────────────── modals */
export function Modal({
  open, onClose, title, subtitle, children, footer, width = 'max-w-xl',
}: {
  open: boolean; onClose: () => void; title: string; subtitle?: string;
  children: ReactNode; footer?: ReactNode; width?: string;
}) {
  useEffect(() => {
    if (!open) return;
    const onKey = (e: KeyboardEvent) => { if (e.key === 'Escape') onClose(); };
    document.addEventListener('keydown', onKey);
    document.body.style.overflow = 'hidden';
    return () => { document.removeEventListener('keydown', onKey); document.body.style.overflow = ''; };
  }, [open, onClose]);

  if (!open) return null;
  return (
    <div className="fixed inset-0 z-50 flex items-end justify-center overflow-y-auto bg-black/60 p-0 backdrop-blur-sm sm:items-center sm:p-6">
      <div className="absolute inset-0" onClick={onClose} aria-hidden />
      <div className={`anim-pop card relative z-10 w-full ${width} max-h-[92vh] overflow-y-auto`} style={{ background: 'var(--panel)' }}>
        <div className="flex items-start justify-between gap-4 border-b border-line p-5">
          <div>
            <h3 className="text-lg font-bold">{title}</h3>
            {subtitle && <p className="mt-0.5 text-xs text-muted">{subtitle}</p>}
          </div>
          <button onClick={onClose} className="rounded-lg p-1.5 text-muted transition hover:bg-panel2 hover:text-ink" aria-label="إغلاق">
            <X size={18} />
          </button>
        </div>
        <div className="p-5">{children}</div>
        {footer && <div className="flex flex-wrap justify-end gap-2 border-t border-line p-4">{footer}</div>}
      </div>
    </div>
  );
}

export function Toasts() {
  const { toasts, dismissToast } = useApp();
  return (
    <div className="pointer-events-none fixed bottom-5 start-1/2 z-[60] flex w-[min(92vw,26rem)] -translate-x-1/2 flex-col gap-2 sm:start-6 sm:translate-x-0">
      {toasts.map((t) => (
        <div
          key={t.id}
          className="anim-in card pointer-events-auto flex items-center gap-3 px-4 py-3 text-sm"
          style={{
            borderColor: t.kind === 'error' ? 'color-mix(in oklab,#ef4444 45%,var(--border))'
              : t.kind === 'info' ? 'var(--border)'
              : 'color-mix(in oklab,var(--accent) 45%,var(--border))',
            background: 'var(--panel)',
          }}
        >
          <span
            className="grid h-7 w-7 shrink-0 place-items-center rounded-full"
            style={{ background: t.kind === 'error' ? 'rgb(239 68 68 / .15)' : 'color-mix(in oklab,var(--accent) 18%,transparent)' }}
          >
            {t.kind === 'error' ? <TriangleAlert size={15} className="text-rose-400" />
              : t.kind === 'info' ? <Info size={15} className="text-muted" />
              : <Check size={15} style={{ color: 'var(--accent)' }} />}
          </span>
          <span className="flex-1 leading-snug">{t.message}</span>
          <button onClick={() => dismissToast(t.id)} className="text-muted hover:text-ink" aria-label="إخفاء"><X size={14} /></button>
        </div>
      ))}
    </div>
  );
}

/* ─────────────────────────────────────────────────────────────── data visual */
export function StatCard({
  label, value, hint, icon, tone = 'accent', trend,
}: { label: string; value: string; hint?: string; icon: ReactNode; tone?: 'accent' | 'sky' | 'amber' | 'rose'; trend?: string }) {
  const tones = {
    accent: 'var(--accent)', sky: '#38bdf8', amber: '#f59e0b', rose: '#f43f5e',
  } as const;
  const color = tones[tone];
  return (
    <Card hover className="relative overflow-hidden p-4">
      <div className="flex items-start justify-between gap-3">
        <div>
          <p className="text-[.75rem] font-medium text-muted">{label}</p>
          <p className="num mt-1.5 text-[1.6rem] font-bold leading-none">{value}</p>
          {hint && <p className="mt-1.5 text-[.7rem] text-muted">{hint}</p>}
        </div>
        <span className="grid h-9 w-9 place-items-center rounded-xl" style={{ background: `color-mix(in oklab, ${color} 16%, transparent)`, color }}>
          {icon}
        </span>
      </div>
      <div className="pointer-events-none absolute -bottom-8 -end-6 h-20 w-20 rounded-full opacity-[.16] blur-xl" style={{ background: color }} />
      {trend && <span className="mt-2 inline-block text-[.7rem] font-semibold" style={{ color }}>{trend}</span>}
    </Card>
  );
}

export function BarChart({ data, height = 150, money = false, format }: {
  data: { label: string; value: number }[]; height?: number; money?: boolean;
  format?: (n: number) => string;
}) {
  const max = Math.max(1, ...data.map((d) => d.value));
  const [hover, setHover] = useState<number | null>(null);
  return (
    <div className="w-full">
      <div className="flex items-end gap-2" style={{ height }}>
        {data.map((d, i) => {
          const h = Math.max(3, (d.value / max) * (height - 22));
          return (
            <div key={`${d.label}-${i}`} className="group relative flex flex-1 flex-col items-center justify-end gap-1.5">
              {hover === i && (
                <span className="absolute -top-1 z-10 whitespace-nowrap rounded-md border border-line bg-panel px-2 py-1 text-[.68rem] font-semibold shadow-lg">
                  {format ? format(d.value) : d.value.toLocaleString('en-US')}
                </span>
              )}
              <div
                onMouseEnter={() => setHover(i)}
                onMouseLeave={() => setHover(null)}
                className="w-full rounded-t-md transition-all"
                style={{
                  height: h,
                  background: hover === i
                    ? 'var(--accent)'
                    : 'linear-gradient(to top, color-mix(in oklab,var(--accent) 30%, transparent), color-mix(in oklab,var(--accent) 75%, transparent))',
                }}
              />
            </div>
          );
        })}
      </div>
      <div className="mt-2 flex gap-2">
        {data.map((d, i) => (
          <span key={`${d.label}-l-${i}`} className="flex-1 truncate text-center text-[.66rem] text-muted">{d.label}</span>
        ))}
      </div>
      {money && <span className="sr-only">revenue</span>}
    </div>
  );
}

export function Ring({ value, max, size = 62, label }: { value: number; max: number; size?: number; label?: string }) {
  const pct = Math.max(0, Math.min(1, max > 0 ? value / max : 0));
  const r = (size - 8) / 2;
  const c = 2 * Math.PI * r;
  const color = pct > 0.5 ? 'var(--accent)' : pct > 0.2 ? '#f59e0b' : '#f43f5e';
  return (
    <div className="relative grid place-items-center" style={{ width: size, height: size }}>
      <svg width={size} height={size} className="-rotate-90">
        <circle cx={size / 2} cy={size / 2} r={r} fill="none" stroke="var(--border)" strokeWidth={6} />
        <circle
          cx={size / 2} cy={size / 2} r={r} fill="none" stroke={color} strokeWidth={6}
          strokeDasharray={c} strokeDashoffset={c * (1 - pct)} strokeLinecap="round"
          style={{ transition: 'stroke-dashoffset .6s ease' }}
        />
      </svg>
      <span className="absolute text-[.72rem] font-bold">{label}</span>
    </div>
  );
}

export function EmptyState({ icon, title, hint, action }: { icon: ReactNode; title: string; hint?: string; action?: ReactNode }) {
  return (
    <div className="flex flex-col items-center justify-center gap-2 px-6 py-14 text-center">
      <div className="grid h-12 w-12 place-items-center rounded-2xl border border-line bg-panel2 text-muted">{icon}</div>
      <p className="mt-1 font-semibold">{title}</p>
      {hint && <p className="max-w-sm text-sm text-muted">{hint}</p>}
      {action && <div className="mt-2">{action}</div>}
    </div>
  );
}

export function Segmented<T extends string>({ value, options, onChange }: {
  value: T; options: { value: T; label: string }[]; onChange: (v: T) => void;
}) {
  return (
    <div className="inline-flex rounded-xl border border-line bg-panel2 p-1">
      {options.map((o) => (
        <button
          key={o.value}
          onClick={() => onChange(o.value)}
          className="rounded-lg px-3 py-1.5 text-[.78rem] font-semibold transition"
          style={value === o.value
            ? { background: 'color-mix(in oklab,var(--accent) 18%,transparent)', color: 'var(--text)' }
            : { color: 'var(--muted)' }}
        >
          {o.label}
        </button>
      ))}
    </div>
  );
}

export function useDebounced<T>(value: T, delay = 250): T {
  const [v, setV] = useState(value);
  const ref = useRef<number | undefined>(undefined);
  useEffect(() => {
    ref.current = window.setTimeout(() => setV(value), delay);
    return () => window.clearTimeout(ref.current);
  }, [value, delay]);
  return v;
}
