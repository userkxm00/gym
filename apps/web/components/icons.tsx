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

export const WhatsAppIcon = (p: IconProps) =>
  base({ ...p, fill: 'currentColor', stroke: 'none', children: (<path d="M17.472 14.382c-.297-.149-1.758-.867-2.03-.967-.273-.099-.471-.148-.67.15-.197.297-.767.966-.94 1.164-.173.199-.347.223-.644.075-.297-.15-1.255-.463-2.39-1.475-.883-.788-1.48-1.761-1.653-2.059-.173-.297-.018-.458.13-.606.134-.133.298-.347.446-.52.149-.174.198-.298.298-.497.099-.198.05-.371-.025-.52-.075-.149-.669-1.612-.916-2.207-.242-.579-.487-.5-.669-.51-.173-.008-.371-.01-.57-.01-.198 0-.52.074-.792.372-.272.297-1.04 1.016-1.04 2.479 0 1.462 1.065 2.875 1.213 3.074.149.198 2.096 3.2 5.077 4.487.709.306 1.262.489 1.694.625.712.227 1.36.195 1.871.118.571-.085 1.758-.719 2.006-1.413.248-.694.248-1.289.173-1.413-.074-.124-.272-.198-.57-.347m-5.421 7.403h-.004a9.87 9.87 0 0 1-5.031-1.378l-.361-.214-3.741.982.998-3.648-.235-.374a9.86 9.86 0 0 1-1.51-5.26c.001-5.45 4.436-9.884 9.888-9.884 2.64 0 5.122 1.03 6.988 2.898a9.825 9.825 0 0 1 2.893 6.994c-.003 5.45-4.437 9.884-9.885 9.884m8.413-18.297A11.815 11.815 0 0 0 12.05 0C5.495 0 .16 5.335.157 11.892c0 2.096.547 4.142 1.588 5.945L.057 24l6.305-1.654a11.882 11.882 0 0 0 5.683 1.448h.005c6.554 0 11.89-5.335 11.893-11.893a11.821 11.821 0 0 0-3.48-8.413Z" />) });
