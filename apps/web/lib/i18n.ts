export type Lang = 'fr' | 'en';

export const dict = {
  fr: {
    navHome: 'Accueil',
    navCheck: 'Mon abonnement',
    navPlans: 'Formules',
    navTrainers: 'Coachs',
    navSchedule: 'Planning',
    navNews: 'Actualités',
    heroBadge: 'Bienvenue dans votre salle',
    ctaCheck: 'Vérifier mon abonnement',
    ctaPlans: 'Voir les formules',
    open: 'Ouvert',
    closed: 'Fermé',
    hoursTitle: 'Horaires',
    hoursToday: "Aujourd'hui",
    locationTitle: 'Adresse',
    contactTitle: 'Contact',
    callUs: 'Appeler',
    whatsappUs: 'WhatsApp',
    getDirections: 'Itinéraire',
    // check page
    checkTitle: 'Vérifier mon abonnement',
    checkSubtitle:
      'Entrez votre numéro de téléphone ou le code figurant sur votre carte de membre pour voir les jours restants de votre abonnement.',
    checkPlaceholder: 'Ex : 0550 00 00 00 ou GF12AB34',
    checkButton: 'Vérifier',
    checking: 'Vérification...',
    notFoundTitle: 'Aucun membre trouvé',
    notFoundText:
      "Aucun abonnement ne correspond à ces informations. Vérifiez le numéro ou le code, ou adressez-vous à l'accueil de la salle.",
    daysLeft: 'jours restants',
    endsOn: "Fin le",
    yourPlan: 'Votre formule',
    statusActive: 'Actif',
    statusFrozen: 'Gelé',
    statusExpired: 'Expiré',
    statusNone: 'Aucun abonnement',
    demoHint:
      "Mode démo : ce site n'est pas encore relié à Supabase. Essayez le numéro 0550000000 pour voir un exemple.",
    privacyNote:
      'Seul le statut de votre propre abonnement est affiché. Aucune autre donnée n\'est visible.',
    // plans
    plansTitle: 'Nos formules',
    plansSubtitle: 'Les tarifs sont les mêmes à l’accueil. Rien de caché, rien à signer dans le dos.',
    daysWord: 'jours',
    sessionsWord: 'séances',
    unlimited: 'Accès illimité',
    plansEmpty: 'Les formules seront bientôt affichées ici.',
    // trainers
    trainersTitle: 'Nos coachs',
    trainersSubtitle: 'Trois coachs, trois styles. Passez leur dire bonjour avant de vous inscrire.',
    trainersEmpty: 'Les coachs seront bientôt présentés ici.',
    // schedule
    scheduleTitle: 'Planning des cours',
    scheduleSubtitle: 'Les cours de la semaine. En cas de changement, on l’affiche ici avant de vous laisser devant une porte fermée.',
    scheduleEmpty: 'Le planning sera bientôt publié ici.',
    room: 'Salle',
    // news
    newsTitle: 'Actualités & offres',
    newsSubtitle: 'Ce qui change à la salle : travaux, offres, nouveaux cours.',
    newsEmpty: 'Aucune actualité pour le moment.',
    // footer
    footerText: 'Le site de la salle : horaires, formules et votre abonnement. Pour le reste, passez nous voir.',
    rights: 'Tous droits réservés.',
    mostPopular: 'Le plus populaire',
    perDay: 'par jour',
    statPlans: 'formules',
    statCoaches: 'coachs',
    statClasses: 'cours / semaine',
    newBadge: 'Nouveauté',
  },
  en: {
    navHome: 'Home',
    navCheck: 'My subscription',
    navPlans: 'Plans',
    navTrainers: 'Coaches',
    navSchedule: 'Schedule',
    navNews: 'News',
    heroBadge: 'Welcome to your gym',
    ctaCheck: 'Check my subscription',
    ctaPlans: 'See the plans',
    open: 'Open',
    closed: 'Closed',
    hoursTitle: 'Opening hours',
    hoursToday: 'Today',
    locationTitle: 'Address',
    contactTitle: 'Contact',
    callUs: 'Call',
    whatsappUs: 'WhatsApp',
    getDirections: 'Get directions',
    checkTitle: 'Check my subscription',
    checkSubtitle:
      'Enter your phone number or the code on your member card to see how many days remain on your subscription.',
    checkPlaceholder: 'E.g. 0550 00 00 00 or GF12AB34',
    checkButton: 'Check',
    checking: 'Checking...',
    notFoundTitle: 'No member found',
    notFoundText:
      'No subscription matches this information. Check the number or code, or ask at the gym reception desk.',
    daysLeft: 'days remaining',
    endsOn: 'Ends on',
    yourPlan: 'Your plan',
    statusActive: 'Active',
    statusFrozen: 'Frozen',
    statusExpired: 'Expired',
    statusNone: 'No subscription',
    demoHint:
      'Demo mode: this website is not linked to Supabase yet. Try the number 0550000000 to see an example.',
    privacyNote:
      'Only the status of your own subscription is shown. No other data is visible.',
    plansTitle: 'Our plans',
    plansSubtitle: 'Same prices at the front desk. Nothing hidden, nothing signed behind your back.',
    daysWord: 'days',
    sessionsWord: 'sessions',
    unlimited: 'Unlimited access',
    plansEmpty: 'Plans will be displayed here soon.',
    trainersTitle: 'Our coaches',
    trainersSubtitle: 'Three coaches, three styles. Come say hi before you sign up.',
    trainersEmpty: 'Coaches will be presented here soon.',
    scheduleTitle: 'Class schedule',
    scheduleSubtitle: 'This week’s classes. If a time changes, we post it here rather than leave you at a locked door.',
    scheduleEmpty: 'The schedule will be published here soon.',
    room: 'Room',
    newsTitle: 'News & offers',
    newsSubtitle: 'What changes at the gym: works, offers, new classes.',
    newsEmpty: 'No news yet.',
    footerText: 'The gym’s website: hours, plans and your subscription. For everything else, drop by.',
    rights: 'All rights reserved.',
    mostPopular: 'Most popular',
    perDay: 'per day',
    statPlans: 'plans',
    statCoaches: 'coaches',
    statClasses: 'classes / week',
    newBadge: 'New',
  },
} as const;

export type DictKey = keyof (typeof dict)['fr'];
export type Dict = Record<DictKey, string>;

export function detectInitialLang(): Lang {
  if (typeof window === 'undefined') return 'fr';
  const saved = window.localStorage.getItem('gymflow-lang');
  if (saved === 'fr' || saved === 'en') return saved;
  const nav = window.navigator.language?.toLowerCase() ?? '';
  return nav.startsWith('en') ? 'en' : 'fr';
}

export function localeFor(lang: Lang): string {
  return lang === 'fr' ? 'fr-DZ' : 'en-US';
}
