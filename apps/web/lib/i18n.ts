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
    plansSubtitle: 'Choisissez la durée qui vous convient. Tarifs affichés en dinars (DA), ajustables à tout moment par la salle.',
    daysWord: 'jours',
    sessionsWord: 'séances',
    unlimited: 'Accès illimité',
    plansEmpty: 'Les formules seront bientôt affichées ici.',
    // trainers
    trainersTitle: 'Nos coachs',
    trainersSubtitle: 'Une équipe passionnée pour vous accompagner dans vos objectifs.',
    trainersEmpty: 'Les coachs seront bientôt présentés ici.',
    // schedule
    scheduleTitle: 'Planning des cours',
    scheduleSubtitle: 'Le programme hebdomadaire des cours collectifs de la salle.',
    scheduleEmpty: 'Le planning sera bientôt publié ici.',
    room: 'Salle',
    // news
    newsTitle: 'Actualités & offres',
    newsSubtitle: 'Les dernières nouvelles et promotions de votre salle.',
    newsEmpty: 'Aucune actualité pour le moment.',
    // footer
    footerText: 'Votre salle, vos horaires et votre abonnement — en un coup d\'œil.',
    rights: 'Tous droits réservés.',
    mostPopular: 'Le plus populaire',
    perDay: 'par jour',
    statPlans: 'formules',
    statCoaches: 'coachs',
    statClasses: 'cours / semaine',
    newBadge: 'Nouveauté',
    nextClass: 'Prochain cours',
    placesWord: 'places',
    allWeek: 'Toute la semaine',
    trainerClasses: 'Voir ses cours',
    whatsappFloat: 'Discuter sur WhatsApp',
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
    plansSubtitle: 'Pick the duration that fits you. Prices are shown in dinars (DZD) and can be adjusted by the gym at any time.',
    daysWord: 'days',
    sessionsWord: 'sessions',
    unlimited: 'Unlimited access',
    plansEmpty: 'Plans will be displayed here soon.',
    trainersTitle: 'Our coaches',
    trainersSubtitle: 'A passionate team to help you reach your goals.',
    trainersEmpty: 'Coaches will be presented here soon.',
    scheduleTitle: 'Class schedule',
    scheduleSubtitle: 'The weekly group class program of the gym.',
    scheduleEmpty: 'The schedule will be published here soon.',
    room: 'Room',
    newsTitle: 'News & offers',
    newsSubtitle: 'The latest news and promotions from your gym.',
    newsEmpty: 'No news yet.',
    footerText: 'Your gym, its hours and your subscription — at a glance.',
    rights: 'All rights reserved.',
    mostPopular: 'Most popular',
    perDay: 'per day',
    statPlans: 'plans',
    statCoaches: 'coaches',
    statClasses: 'classes / week',
    newBadge: 'New',
    nextClass: 'Next class',
    placesWord: 'spots',
    allWeek: 'Full week',
    trainerClasses: 'See classes',
    whatsappFloat: 'Chat on WhatsApp',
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
