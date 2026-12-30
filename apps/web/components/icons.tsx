import type { SVGProps } from 'react';

type IconProps = SVGProps<SVGSVGElement> & { size?: number };

function base({ size = 22, children, ...props }: IconProps) {
  return (
    <svg
      width={size}
      height={size}
      viewBox="0 0 24 24"
      fill="none"
      stroke="currentColor"
      strokeWidth={2}
      strokeLinecap="round"
      strokeLinejoin="round"
      aria-hidden="true"
      {...props}
    >
      {children}
    </svg>
  );
}

export const HomeIcon = (p: IconProps) =>
  base({ ...p, children: (<><path d="m3 9 9-7 9 7v11a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2z" /><path d="M9 22V12h6v10" /></>) });

export const DumbbellIcon = (p: IconProps) =>
  base({ ...p, children: (<><path d="M7 7v10" /><path d="M4 10v4" /><path d="M17 7v10" /><path d="M20 10v4" /><path d="M7 12h10" /></>) });

export const ClockIcon = (p: IconProps) =>
  base({ ...p, children: (<><circle cx="12" cy="12" r="9" /><path d="M12 7v5l3 2" /></>) });

export const MapPinIcon = (p: IconProps) =>
  base({ ...p, children: (<><path d="M20 10c0 6-8 12-8 12S4 16 4 10a8 8 0 0 1 16 0Z" /><circle cx="12" cy="10" r="3" /></>) });

export const PhoneIcon = (p: IconProps) =>
  base({ ...p, children: (<path d="M22 16.92v3a2 2 0 0 1-2.18 2 19.79 19.79 0 0 1-8.63-3.07 19.5 19.5 0 0 1-6-6 19.79 19.79 0 0 1-3.07-8.67A2 2 0 0 1 4.11 2h3a2 2 0 0 1 2 1.72c.13.96.36 1.9.7 2.81a2 2 0 0 1-.45 2.11L8.09 9.91a16 16 0 0 0 6 6l1.27-1.27a2 2 0 0 1 2.11-.45c.91.34 1.85.57 2.81.7A2 2 0 0 1 22 16.92z" />) });

export const MessageIcon = (p: IconProps) =>
  base({ ...p, children: (<path d="M7.9 20A9 9 0 1 0 4 16.1L2 22Z" />) });

export const InstagramIcon = (p: IconProps) =>
  base({ ...p, children: (<><rect x="2.5" y="2.5" width="19" height="19" rx="5" /><circle cx="12" cy="12" r="4" /><path d="M17.2 6.8v.01" /></>) });

export const FacebookIcon = (p: IconProps) =>
  base({ ...p, children: (<path d="M18 2h-3a5 5 0 0 0-5 5v3H7v4h3v8h4v-8h3l1-4h-4V7a1 1 0 0 1 1-1h3z" />) });

export const CalendarIcon = (p: IconProps) =>
  base({ ...p, children: (<><rect x="3" y="5" width="18" height="16" rx="2" /><path d="M3 10h18" /><path d="M8 3v4" /><path d="M16 3v4" /></>) });

export const UsersIcon = (p: IconProps) =>
  base({ ...p, children: (<><circle cx="9" cy="8" r="3.5" /><path d="M2.5 20c0-3.3 2.9-5.5 6.5-5.5s6.5 2.2 6.5 5.5" /><path d="M15.5 4.9a3.5 3.5 0 0 1 0 6.2" /><path d="M17.8 14.7c2.2.6 3.7 2.3 3.7 4.8" /></>) });

export const CheckIcon = (p: IconProps) =>
  base({ ...p, children: (<path d="M20 6 9 17l-5-5" />) });

export const XIcon = (p: IconProps) =>
  base({ ...p, children: (<><path d="M18 6 6 18" /><path d="m6 6 12 12" /></>) });

export const AlertIcon = (p: IconProps) =>
  base({ ...p, children: (<><circle cx="12" cy="12" r="9" /><path d="M12 8v4" /><path d="M12 16v.01" /></>) });

export const SearchIcon = (p: IconProps) =>
  base({ ...p, children: (<><circle cx="11" cy="11" r="7" /><path d="m21 21-4.3-4.3" /></>) });

export const GlobeIcon = (p: IconProps) =>
  base({ ...p, children: (<><circle cx="12" cy="12" r="9" /><path d="M3 12h18" /><path d="M12 3c2.7 3.4 2.7 14.6 0 18" /><path d="M12 3c-2.7 3.4-2.7 14.6 0 18" /></>) });

export const MenuIcon = (p: IconProps) =>
  base({ ...p, children: (<><path d="M4 6h16" /><path d="M4 12h16" /><path d="M4 18h16" /></>) });

export const ArrowRightIcon = (p: IconProps) =>
  base({ ...p, children: (<><path d="M5 12h14" /><path d="m12 5 7 7-7 7" /></>) });

export const ShieldIcon = (p: IconProps) =>
  base({ ...p, children: (<><path d="M12 3l7 3v6c0 4.6-3 7.7-7 9-4-1.3-7-4.4-7-9V6l7-3z" /><path d="m9 11.5 2.2 2.2L15.5 9.5" /></>) });

export const MegaphoneIcon = (p: IconProps) =>
  base({ ...p, children: (<><path d="m3 11 18-6v14L3 13v-2z" /><path d="M11.6 16.8a3 3 0 1 1-5.8-1.6" /></>) });

export const CreditCardIcon = (p: IconProps) =>
  base({ ...p, children: (<><rect x="2.5" y="5" width="19" height="14" rx="2" /><path d="M2.5 10h19" /></>) });

export const SparkleIcon = (p: IconProps) =>
  base({ ...p, children: (<path d="M12 3l1.9 5.8L20 10l-6.1 1.2L12 17l-1.9-5.8L4 10l6.1-1.2L12 3z" />) });

export const SnowflakeIcon = (p: IconProps) =>
  base({ ...p, children: (<><path d="M12 2v20" /><path d="m4 6 16 12" /><path d="M20 6 4 18" /><path d="m9 4 3 3 3-3" /><path d="m9 20 3-3 3 3" /></>) });

export const SunIcon = (p: IconProps) =>
  base({ ...p, children: (<><circle cx="12" cy="12" r="4" /><path d="M12 2v2" /><path d="M12 20v2" /><path d="m4.9 4.9 1.4 1.4" /><path d="m17.7 17.7 1.4 1.4" /><path d="M2 12h2" /><path d="M20 12h2" /><path d="m4.9 19.1 1.4-1.4" /><path d="m17.7 6.3 1.4-1.4" /></>) });

export const MoonIcon = (p: IconProps) =>
  base({ ...p, children: (<path d="M21 12.8A9 9 0 1 1 11.2 3a7 7 0 0 0 9.8 9.8z" />) });

export const ArrowUpIcon = (p: IconProps) =>
  base({ ...p, children: (<><path d="M12 19V5" /><path d="m5 12 7-7 7 7" /></>) });

export const PaletteIcon = (p: IconProps) =>
  base({ ...p, children: (<><path d="M12 22a10 10 0 1 1 10-10c0 2.4-1.9 4-4.2 4h-2.1a2.4 2.4 0 0 0-1.9 3.9c.5.7.1 1.8-.8 2.1" /><path d="M7.5 11v.01" /><path d="M12 7.5v.01" /><path d="M16.5 10.5v.01" /></>) });
