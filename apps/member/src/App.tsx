import { useEffect, useMemo, useRef, useState, type FormEvent, type ReactNode } from 'react';
import qrcode from 'qrcode-generator';
import { getConfig, saveConfig, resetConfig, type MemberConfig } from './lib/config';
import { decodePairingAny, encryptPairing, scanPairingQr, type PairingPayload } from './lib/pairing';
import { getSupabase } from './lib/supabase';
import {
  localize,
  initials,
  nextClassDateISO,
  fmtTime,
  parseWeight,
  DEMO_SUB,
  DEMO_PROGRESS,
  DEMO_PROFILE,
  DEMO_PROGRAMS,
  DEMO_CLASSES,
  type SubResult,
  type Progress,
  type ProgramRow,
  type GymClass,
  type ProfileData,
} from './lib/data';
import { EXERCISES, MUSCLES, EQUIPMENT, type Lang, type MuscleId } from './lib/exercises';

// ---------------------------------------------------------------------------
// UI strings (5 languages, like the rest of GymFlow)
// ---------------------------------------------------------------------------

const STRINGS: Record<Lang, Record<string, string>> = {
  fr: {
    tagline: "Ton abonnement, tes programmes et tes progrès — dans ta poche.",
    enterPhone: "Numéro de téléphone ou code membre",
    enter: "Entrer",
    checking: "Vérification…",
    demoBtn: "Aperçu démo",
    settings: "Réglages",
    gymSettings: "Paramètres de la salle",
    supabaseUrl: "URL Supabase",
    anonKey: "Clé anon Supabase",
    save: "Enregistrer",
    resetDefaults: "Valeurs par défaut",
    logout: "Se déconnecter",
    daysLeft: "jours restants",
    endsOn: "Fin le",
    yourPlan: "Formule",
    sessionsLeft: "Séances restantes",
    visits30: "Visites (30 j)",
    lastVisit: "Dernière visite",
    showAtDesk: "Montre ce code à l'accueil lors de ton arrivée",
    payRenew: "Payer / Renouveler",
    bodyTitle: "Progrès corporel",
    weightLabel: "Poids (kg)",
    addWeight: "Ajouter",
    noBody: "Aucun poids enregistré pour le moment.",
    workoutTitle: "Journal d'entraînement",
    exerciseLabel: "Exercice",
    detailLabel: "Séries × reps @ poids",
    logWorkout: "Enregistrer",
    noWorkouts: "Aucun entraînement enregistré pour le moment.",
    pr: "Record",
    notFound: "Aucun membre trouvé. Vérifie le numéro ou le code.",
    offlineCached: "Hors ligne — dernières données enregistrées",
    retry: "Actualiser",
    home: "Accueil",
    programs: "Programmes",
    exercises: "Exercices",
    schedule: "Planning",
    noPrograms: "Aucun programme pour ta formule pour le moment.",
    startWorkout: "Commencer la séance",
    gymRest: "Repos",
    gymFinish: "Terminer",
    exSearch: "Rechercher un exercice…",
    exAll: "Tous",
    bookClass: "Réserver",
    bookedOk: "Demande envoyée ! La salle te confirmera très vite.",
    spotsLeft: "places restantes",
    full: "Complet",
    noClasses: "Aucun cours ce jour-là.",
    statusActive: "Actif",
    statusFrozen: "Gelé",
    statusExpired: "Expiré",
    statusNone: "Aucun abonnement",
    weightDelta: "depuis le premier relevé",
    close: "Fermer",
    greetMorning: "Bonjour",
    greetAfternoon: "Bon après-midi",
    greetEvening: "Bonsoir",
    theme: "Thème",
    themeDark: "Sombre",
    themeLight: "Clair",
    pairTitle: "Code du club",
    pairScan: "📷 Scanner le QR du club",
    pairScanning: "Scan en cours…",
    pairPastePh: "…ou collez le code du club",
    pairApply: "Relier",
    pairOk: "Club lié ✓ Vous pouvez maintenant vous connecter.",
    pairFail: "Code non reconnu — réessayez ou collez le code.",
    pairShow: "QR de votre club (à afficher à l'accueil)",
    pairShowHint: "Les membres le scannent une fois pour lier leur téléphone à votre club.",
    connGym: "Club connecté",
    profTitle: "Mon profil",
    profHint: "Complétez vos infos — elles sont envoyées à votre club et apparaissent sur son ordinateur.",
    profName: "Nom complet",
    profEmail: "E-mail",
    profPhone: "Téléphone",
    profBirth: "Date de naissance",
    profGender: "Genre",
    profMale: "Homme",
    profFemale: "Femme",
    profOther: "Autre",
    profGenderNone: "Non précisé",
    profNotes: "Notes (allergies, objectifs…)",
    profSaved: "Profil enregistré ✓ Visible par votre club.",
    profFail: "Échec de l'enregistrement — réessayez.",
  },
  en: {
    tagline: "Your subscription, programs and progress — in your pocket.",
    enterPhone: "Phone number or member code",
    enter: "Enter",
    checking: "Checking…",
    demoBtn: "Demo preview",
    settings: "Settings",
    gymSettings: "Gym connection",
    supabaseUrl: "Supabase URL",
    anonKey: "Supabase anon key",
    save: "Save",
    resetDefaults: "Reset to defaults",
    logout: "Log out",
    daysLeft: "days left",
    endsOn: "Ends on",
    yourPlan: "Plan",
    sessionsLeft: "Sessions left",
    visits30: "Visits (30 days)",
    lastVisit: "Last visit",
    showAtDesk: "Show this code at the front desk when you arrive",
    payRenew: "Pay / Renew",
    bodyTitle: "Body progress",
    weightLabel: "Weight (kg)",
    addWeight: "Add",
    noBody: "No weight logged yet.",
    workoutTitle: "Workout log",
    exerciseLabel: "Exercise",
    detailLabel: "Sets × reps @ weight",
    logWorkout: "Log",
    noWorkouts: "No workouts logged yet.",
    pr: "PR",
    notFound: "Member not found. Check the number or code.",
    offlineCached: "Offline — showing last saved data",
    retry: "Refresh",
    home: "Home",
    programs: "Programs",
    exercises: "Exercises",
    schedule: "Schedule",
    noPrograms: "No program for your plan yet.",
    startWorkout: "Start workout",
    gymRest: "Rest",
    gymFinish: "Finish",
    exSearch: "Search exercises…",
    exAll: "All",
    bookClass: "Book",
    bookedOk: "Request sent! The gym will confirm very soon.",
    spotsLeft: "spots left",
    full: "Full",
    noClasses: "No classes this day.",
    statusActive: "Active",
    statusFrozen: "Frozen",
    statusExpired: "Expired",
    statusNone: "No subscription",
    weightDelta: "since first weigh-in",
    close: "Close",
    greetMorning: "Good morning",
    greetAfternoon: "Good afternoon",
    greetEvening: "Good evening",
    theme: "Theme",
    themeDark: "Dark",
    themeLight: "Light",
    pairTitle: "Gym connection code",
    pairScan: "📷 Scan the gym QR",
    pairScanning: "Scanning…",
    pairPastePh: "…or paste the gym code",
    pairApply: "Connect",
    pairOk: "Gym linked ✓ You can sign in now.",
    pairFail: "Code not recognized — try again or paste it.",
    pairShow: "Your gym QR (display it at reception)",
    pairShowHint: "Members scan it once to link their phone to your gym.",
    connGym: "Connected gym",
    profTitle: "My profile",
    profHint: "Fill in your info — it goes straight to your gym and shows on its computer.",
    profName: "Full name",
    profEmail: "Email",
    profPhone: "Phone",
    profBirth: "Birth date",
    profGender: "Gender",
    profMale: "Male",
    profFemale: "Female",
    profOther: "Other",
    profGenderNone: "Not specified",
    profNotes: "Notes (allergies, goals…)",
    profSaved: "Profile saved ✓ Your gym can see it.",
    profFail: "Could not save — try again.",
  },
  ar: {
    tagline: "اشتراكك وبرامجك وتقدمك — في جيبك.",
    enterPhone: "رقم الهاتف أو كود العضو",
    enter: "دخول",
    checking: "جارٍ التحقق…",
    demoBtn: "معاينة تجريبية",
    settings: "الإعدادات",
    gymSettings: "إعدادات القاعة",
    supabaseUrl: "رابط Supabase",
    anonKey: "مفتاح Supabase العام",
    save: "حفظ",
    resetDefaults: "القيم الافتراضية",
    logout: "تسجيل الخروج",
    daysLeft: "يومًا متبقيًا",
    endsOn: "ينتهي في",
    yourPlan: "الخطة",
    sessionsLeft: "الحصص المتبقية",
    visits30: "الزيارات (30 يوم)",
    lastVisit: "آخر زيارة",
    showAtDesk: "أظهر هذا الرمز عند الاستقبال عند وصولك",
    payRenew: "ادفع / جدّد",
    bodyTitle: "تقدم الجسم",
    weightLabel: "الوزن (كغ)",
    addWeight: "إضافة",
    noBody: "لا وزن مسجل بعد.",
    workoutTitle: "سجل التدريب",
    exerciseLabel: "التمرين",
    detailLabel: "المجموعات × التكرارات @ الوزن",
    logWorkout: "تسجيل",
    noWorkouts: "لا تمارين مسجلة بعد.",
    pr: "رقم قياسي",
    notFound: "لم يتم العثور على العضو. تحقق من الرقم أو الكود.",
    offlineCached: "غير متصل — عرض آخر البيانات المحفوظة",
    retry: "تحديث",
    home: "الرئيسية",
    programs: "البرامج",
    exercises: "التمارين",
    schedule: "الحصص",
    noPrograms: "لا يوجد برنامج لخطتك بعد.",
    startWorkout: "ابدأ الحصة",
    gymRest: "راحة",
    gymFinish: "إنهاء",
    exSearch: "ابحث عن تمرين…",
    exAll: "الكل",
    bookClass: "احجز",
    bookedOk: "تم إرسال الطلب! ستؤكد القاعة قريبًا.",
    spotsLeft: "أماكن متبقية",
    full: "ممتلئ",
    noClasses: "لا توجد حصص في هذا اليوم.",
    statusActive: "نشط",
    statusFrozen: "مجمّد",
    statusExpired: "منتهٍ",
    statusNone: "لا اشتراك",
    weightDelta: "منذ أول قياس",
    close: "إغلاق",
    greetMorning: "صباح الخير",
    greetAfternoon: "نهارك سعيد",
    greetEvening: "مساء الخير",
    theme: "المظهر",
    themeDark: "داكن",
    themeLight: "فاتح",
    pairTitle: "رمز اتصال الصالة",
    pairScan: "📷 امسح QR الصالة",
    pairScanning: "جارٍ المسح…",
    pairPastePh: "…أو الصق رمز الصالة",
    pairApply: "ربط",
    pairOk: "تم ربط الصالة ✓ يمكنك تسجيل الدخول الآن.",
    pairFail: "رمز غير معروف — أعد المحاولة أو الصقه يدويًا.",
    pairShow: "QR صالتك (اعرضه في الاستقبال)",
    pairShowHint: "يمسحه الأعضاء مرة واحدة لربط هواتفهم بصالتك.",
    connGym: "الصالة المرتبطة",
    profTitle: "بياناتي",
    profHint: "عمّر معلوماتك — تروح مباشرة لقاعدة صالتك وتظهر في حاسوبها.",
    profName: "الاسم الكامل",
    profEmail: "البريد الإلكتروني",
    profPhone: "الهاتف",
    profBirth: "تاريخ الميلاد",
    profGender: "الجنس",
    profMale: "ذكر",
    profFemale: "أنثى",
    profOther: "آخر",
    profGenderNone: "غير محدد",
    profNotes: "ملاحظات (حساسية، أهداف…)",
    profSaved: "تم الحفظ ✓ صالتك تراه الآن.",
    profFail: "تعذر الحفظ — أعد المحاولة.",
  },
  es: {
    tagline: "Tu suscripción, programas y progreso — en tu bolsillo.",
    enterPhone: "Teléfono o código de miembro",
    enter: "Entrar",
    checking: "Comprobando…",
    demoBtn: "Vista demo",
    settings: "Ajustes",
    gymSettings: "Conexión del gimnasio",
    supabaseUrl: "URL de Supabase",
    anonKey: "Clave anon de Supabase",
    save: "Guardar",
    resetDefaults: "Valores predeterminados",
    logout: "Cerrar sesión",
    daysLeft: "días restantes",
    endsOn: "Termina el",
    yourPlan: "Plan",
    sessionsLeft: "Sesiones restantes",
    visits30: "Visitas (30 días)",
    lastVisit: "Última visita",
    showAtDesk: "Muestra este código en recepción al llegar",
    payRenew: "Pagar / Renovar",
    bodyTitle: "Progreso corporal",
    weightLabel: "Peso (kg)",
    addWeight: "Añadir",
    noBody: "Aún no hay peso registrado.",
    workoutTitle: "Registro de entrenamiento",
    exerciseLabel: "Ejercicio",
    detailLabel: "Series × reps @ peso",
    logWorkout: "Registrar",
    noWorkouts: "Aún no hay entrenamientos.",
    pr: "Récord",
    notFound: "Miembro no encontrado. Verifica el número o código.",
    offlineCached: "Sin conexión — últimos datos guardados",
    retry: "Actualizar",
    home: "Inicio",
    programs: "Programas",
    exercises: "Ejercicios",
    schedule: "Horario",
    noPrograms: "Aún no hay programa para tu plan.",
    startWorkout: "Empezar entrenamiento",
    gymRest: "Descanso",
    gymFinish: "Terminar",
    exSearch: "Buscar ejercicio…",
    exAll: "Todos",
    bookClass: "Reservar",
    bookedOk: "¡Solicitud enviada! El gimnasio confirmará pronto.",
    spotsLeft: "lugares libres",
    full: "Completo",
    noClasses: "Sin clases este día.",
    statusActive: "Activo",
    statusFrozen: "Congelado",
    statusExpired: "Expirado",
    statusNone: "Sin suscripción",
    weightDelta: "desde el primer registro",
    close: "Cerrar",
    greetMorning: "Buenos días",
    greetAfternoon: "Buenas tardes",
    greetEvening: "Buenas tardes",
    theme: "Tema",
    themeDark: "Oscuro",
    themeLight: "Claro",
    pairTitle: "Código de conexión del club",
    pairScan: "📷 Escanear el QR del club",
    pairScanning: "Escaneando…",
    pairPastePh: "…o pega el código del club",
    pairApply: "Conectar",
    pairOk: "Club vinculado ✓ Ya puedes iniciar sesión.",
    pairFail: "Código no reconocido — inténtalo de nuevo o pégalo.",
    pairShow: "QR de tu club (muéstralo en recepción)",
    pairShowHint: "Los miembros lo escanean una vez para vincular su móvil a tu club.",
    connGym: "Club vinculado",
    profTitle: "Mi perfil",
    profHint: "Completa tus datos — van directos a tu club y aparecen en su ordenador.",
    profName: "Nombre completo",
    profEmail: "Correo",
    profPhone: "Teléfono",
    profBirth: "Fecha de nacimiento",
    profGender: "Género",
    profMale: "Hombre",
    profFemale: "Mujer",
    profOther: "Otro",
    profGenderNone: "Sin especificar",
    profNotes: "Notas (alergias, objetivos…)",
    profSaved: "Perfil guardado ✓ Tu club ya lo ve.",
    profFail: "No se pudo guardar — inténtalo de nuevo.",
  },
  de: {
    tagline: "Dein Abo, Pläne und Fortschritt — in deiner Tasche.",
    enterPhone: "Telefonnummer oder Mitgliedscode",
    enter: "Eintreten",
    checking: "Wird geprüft…",
    demoBtn: "Demo-Vorschau",
    settings: "Einstellungen",
    gymSettings: "Gym-Verbindung",
    supabaseUrl: "Supabase-URL",
    anonKey: "Supabase Anon-Key",
    save: "Speichern",
    resetDefaults: "Standardwerte",
    logout: "Abmelden",
    daysLeft: "Tage übrig",
    endsOn: "Endet am",
    yourPlan: "Tarif",
    sessionsLeft: "Verbleibende Einheiten",
    visits30: "Besuche (30 Tage)",
    lastVisit: "Letzter Besuch",
    showAtDesk: "Zeige diesen Code bei deiner Ankunft an der Rezeption",
    payRenew: "Zahlen / Verlängern",
    bodyTitle: "Körperfortschritt",
    weightLabel: "Gewicht (kg)",
    addWeight: "Eintragen",
    noBody: "Noch kein Gewicht eingetragen.",
    workoutTitle: "Trainingsprotokoll",
    exerciseLabel: "Übung",
    detailLabel: "Sätze × Wdh. @ Gewicht",
    logWorkout: "Eintragen",
    noWorkouts: "Noch keine Trainings eingetragen.",
    pr: "Rekord",
    notFound: "Mitglied nicht gefunden. Prüfe Nummer oder Code.",
    offlineCached: "Offline — zuletzt gespeicherte Daten",
    retry: "Aktualisieren",
    home: "Start",
    programs: "Pläne",
    exercises: "Übungen",
    schedule: "Stundenplan",
    noPrograms: "Noch kein Plan für deinen Tarif.",
    startWorkout: "Training starten",
    gymRest: "Pause",
    gymFinish: "Fertig",
    exSearch: "Übung suchen…",
    exAll: "Alle",
    bookClass: "Buchen",
    bookedOk: "Anfrage gesendet! Das Gym bestätigt bald.",
    spotsLeft: "Plätze frei",
    full: "Ausgebucht",
    noClasses: "Keine Kurse an diesem Tag.",
    statusActive: "Aktiv",
    statusFrozen: "Eingefroren",
    statusExpired: "Abgelaufen",
    statusNone: "Kein Abo",
    weightDelta: "seit der ersten Messung",
    close: "Schließen",
    greetMorning: "Guten Morgen",
    greetAfternoon: "Guten Tag",
    greetEvening: "Guten Abend",
    theme: "Design",
    themeDark: "Dunkel",
    themeLight: "Hell",
    pairTitle: "Club-Verbindungscode",
    pairScan: "📷 Club-QR scannen",
    pairScanning: "Scannen…",
    pairPastePh: "…oder Club-Code einfügen",
    pairApply: "Verbinden",
    pairOk: "Club verbunden ✓ Du kannst dich jetzt anmelden.",
    pairFail: "Code nicht erkannt — erneut versuchen oder einfügen.",
    pairShow: "Dein Club-QR (am Empfang anzeigen)",
    pairShowHint: "Mitglieder scannen ihn einmal, um ihr Handy mit deinem Club zu verbinden.",
    connGym: "Verbundenes Studio",
    profTitle: "Mein Profil",
    profHint: "Vervollständige deine Daten — sie gehen direkt an dein Studio und erscheinen auf dessen Computer.",
    profName: "Vollständiger Name",
    profEmail: "E-Mail",
    profPhone: "Telefon",
    profBirth: "Geburtsdatum",
    profGender: "Geschlecht",
    profMale: "Männlich",
    profFemale: "Weiblich",
    profOther: "Andere",
    profGenderNone: "Nicht angegeben",
    profNotes: "Notizen (Allergien, Ziele…)",
    profSaved: "Profil gespeichert ✓ Dein Studio kann es sehen.",
    profFail: "Speichern fehlgeschlagen — erneut versuchen.",
  },
};

const LOCALES: Record<Lang, string> = {
  fr: 'fr-FR',
  en: 'en-US',
  ar: 'ar-DZ',
  es: 'es-ES',
  de: 'de-DE',
};

const LANG_LABELS: Record<Lang, string> = {
  fr: 'FR',
  en: 'EN',
  ar: 'عربي',
  es: 'ES',
  de: 'DE',
};

// ---------------------------------------------------------------------------
// Small inline icons (stroke style, no assets needed)
// ---------------------------------------------------------------------------

function Svg({ children, size = 22 }: { children: ReactNode; size?: number }) {
  return (
    <svg
      width={size}
      height={size}
      viewBox="0 0 24 24"
      fill="none"
      stroke="currentColor"
      strokeWidth="2"
      strokeLinecap="round"
      strokeLinejoin="round"
      aria-hidden="true"
    >
      {children}
    </svg>
  );
}

const IconHome = () => (
  <Svg>
    <path d="M3 9l9-7 9 7v11a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2z" />
    <path d="M9 22V12h6v10" />
  </Svg>
);
const IconList = () => (
  <Svg>
    <path d="M8 6h13M8 12h13M8 18h13" />
    <path d="M3.5 6h.01M3.5 12h.01M3.5 18h.01" />
  </Svg>
);
const IconDumbbell = () => (
  <Svg>
    <path d="M7 6.5v11M17 6.5v11M3.5 9v6M20.5 9v6M7 12h10" />
  </Svg>
);
const IconCalendar = () => (
  <Svg>
    <rect x="3" y="4" width="18" height="18" rx="2" />
    <path d="M16 2v4M8 2v4M3 10h18" />
  </Svg>
);
const IconGear = () => (
  <Svg>
    <circle cx="12" cy="12" r="3" />
    <path d="M12 2v3M12 19v3M2 12h3M19 12h3M4.9 4.9l2.1 2.1M17 17l2.1 2.1M19.1 4.9L17 7M7 17l-2.1 2.1" />
  </Svg>
);
const IconSearch = () => (
  <Svg size={18}>
    <circle cx="11" cy="11" r="7" />
    <path d="M21 21l-4.5-4.5" />
  </Svg>
);
const IconRefresh = () => (
  <Svg size={18}>
    <path d="M21 12a9 9 0 1 1-2.64-6.36" />
    <path d="M21 3v6h-6" />
  </Svg>
);

// ---------------------------------------------------------------------------
// QR code of the member code (for the front desk)
// ---------------------------------------------------------------------------

function QrBox({ value }: { value: string }) {
  const svg = useMemo(() => {
    try {
      const qr = qrcode(0, 'M');
      qr.addData(value);
      qr.make();
      return qr.createSvgTag(5, 10);
    } catch {
      return '';
    }
  }, [value]);
  if (!svg) {
    return (
      <div className="qr-box">
        <div style={{ color: '#111', fontWeight: 800, padding: 24, fontSize: 20 }}>{value}</div>
      </div>
    );
  }
  return <div className="qr-box" dangerouslySetInnerHTML={{ __html: svg }} />;
}

// ---------------------------------------------------------------------------
// Gym Mode: program checklist + rest timers (steal from wger)
// ---------------------------------------------------------------------------

function beep() {
  try {
    const AC =
      window.AudioContext ||
      (window as unknown as { webkitAudioContext: typeof AudioContext }).webkitAudioContext;
    const ctx = new AC();
    const o = ctx.createOscillator();
    const g = ctx.createGain();
    o.frequency.value = 880;
    o.connect(g);
    g.connect(ctx.destination);
    const t0 = ctx.currentTime;
    g.gain.setValueAtTime(0.16, t0);
    g.gain.exponentialRampToValueAtTime(0.001, t0 + 0.35);
    o.start(t0);
    o.stop(t0 + 0.4);
  } catch {
    /* audio unavailable */
  }
}

function GymMode({
  title,
  lines,
  t,
  onClose,
}: {
  title: string;
  lines: string[];
  t: Record<string, string>;
  onClose: () => void;
}) {
  const [done, setDone] = useState<Record<number, boolean>>({});
  const [rest, setRest] = useState<{ ends: number; dur: number } | null>(null);
  const [, setTick] = useState(0);
  const beepedRef = useRef(false);

  useEffect(() => {
    if (!rest) return;
    const iv = setInterval(() => {
      setTick((x) => x + 1);
      if (Date.now() >= rest.ends && !beepedRef.current) {
        beepedRef.current = true;
        beep();
        setRest(null);
      }
    }, 200);
    return () => clearInterval(iv);
  }, [rest]);

  const doneCount = lines.filter((_, i) => done[i]).length;
  const restLeft = rest ? Math.max(0, Math.ceil((rest.ends - Date.now()) / 1000)) : 0;

  return (
    <div>
      <div style={{ fontWeight: 900, fontSize: 18, marginBottom: 4 }}>{title}</div>
      <div className="bar-track" style={{ marginTop: 8 }}>
        <div
          className="bar-fill"
          style={{ width: `${lines.length ? (doneCount / lines.length) * 100 : 0}%` }}
        />
      </div>
      <div className="muted" style={{ fontSize: 12.5, fontWeight: 700, marginTop: 6 }}>
        {doneCount} / {lines.length}
      </div>

      {rest && (
        <div style={{ marginTop: 16 }}>
          {(() => {
            const C = 2 * Math.PI * 54;
            return (
              <div className="rest-ring-wrap">
                <svg className="ring-svg" width="132" height="132" viewBox="0 0 132 132">
                  <circle className="ring-track" cx="66" cy="66" r="54" fill="none" strokeWidth="9" />
                  <circle
                    cx="66"
                    cy="66"
                    r="54"
                    fill="none"
                    strokeWidth="9"
                    stroke="#38bdf8"
                    strokeLinecap="round"
                    strokeDasharray={C}
                    strokeDashoffset={C * (1 - restLeft / rest.dur)}
                    style={{ transition: 'stroke-dashoffset .2s linear' }}
                  />
                </svg>
                <div
                  className="days-ring-center"
                  style={{ flexDirection: 'column' }}
                >
                  <div className="rest-time">
                    {Math.floor(restLeft / 60)}:{String(restLeft % 60).padStart(2, '0')}
                  </div>
                  <div className="muted" style={{ fontSize: 12.5, fontWeight: 700 }}>
                    {t.gymRest}
                  </div>
                </div>
              </div>
            );
          })()}
        </div>
      )}

      <div style={{ marginTop: 14 }}>
        {lines.map((line, i) => (
          <div className="gym-row" key={i}>
            <button
              type="button"
              className={`gym-check${done[i] ? ' done' : ''}`}
              onClick={() => setDone((d) => ({ ...d, [i]: !d[i] }))}
            >
              {done[i] ? '✓' : '○'}
            </button>
            <span className={`gym-text${done[i] ? ' done' : ''}`}>{line}</span>
            {[60, 90, 120].map((s) => (
              <button
                key={s}
                type="button"
                className="rest-btn"
                onClick={() => {
                  beepedRef.current = false;
                  setRest({ ends: Date.now() + s * 1000, dur: s });
                }}
              >
                {s}s
              </button>
            ))}
          </div>
        ))}
      </div>

      <button type="button" className="btn-primary btn-block" style={{ marginTop: 18 }} onClick={onClose}>
        {t.gymFinish}
      </button>
    </div>
  );
}

// ---------------------------------------------------------------------------
// App
// ---------------------------------------------------------------------------

type Tab = 'home' | 'programs' | 'exercises' | 'schedule';

interface CachePayload {
  sub: SubResult;
  progress: Progress | null;
  programs: ProgramRow[];
  classes: GymClass[];
  booked: Record<string, number>;
  profile?: ProfileData | null;
}

function readCache(): CachePayload | null {
  try {
    const raw = localStorage.getItem('gf_cache_v1');
    if (!raw) return null;
    return JSON.parse(raw) as CachePayload;
  } catch {
    return null;
  }
}

export default function App() {
  const [cfg, setCfg] = useState<MemberConfig>(() => getConfig());
  const sb = useMemo(() => getSupabase(cfg), [cfg]);
  const [lang, setLangState] = useState<Lang>(() => {
    const saved = (() => {
      try {
        return localStorage.getItem('gf_lang');
      } catch {
        return null;
      }
    })();
    return (['fr', 'en', 'ar', 'es', 'de'].includes(saved ?? '') ? saved : 'fr') as Lang;
  });
  const [theme, setTheme] = useState<'dark' | 'light'>(() => {
    try {
      return localStorage.getItem('gf_theme') === 'light' ? 'light' : 'dark';
    } catch {
      return 'dark';
    }
  });
  useEffect(() => {
    try {
      localStorage.setItem('gf_theme', theme);
    } catch {
      /* ignore */
    }
  }, [theme]);
  const t = STRINGS[lang];
  const isRtl = lang === 'ar';

  const [identifier, setIdentifier] = useState<string>(() => {
    try {
      return localStorage.getItem('gf_id') ?? '';
    } catch {
      return '';
    }
  });
  const [gateInput, setGateInput] = useState('');
  const [sub, setSub] = useState<SubResult | null>(() => readCache()?.sub ?? null);
  const [progress, setProgress] = useState<Progress | null>(() => readCache()?.progress ?? null);
  const [programs, setPrograms] = useState<ProgramRow[]>(() => readCache()?.programs ?? []);
  const [classes, setClasses] = useState<GymClass[]>(() => readCache()?.classes ?? []);
  const [booked, setBooked] = useState<Record<string, number>>(() => readCache()?.booked ?? {});
  const [demo, setDemo] = useState(false);
  const [screen, setScreen] = useState<'gate' | 'app'>(() => (readCache()?.sub ? 'app' : 'gate'));
  const [tab, setTab] = useState<Tab>('home');
  const [loading, setLoading] = useState(false);
  const [error, setError] = useState('');
  const [online, setOnline] = useState(typeof navigator !== 'undefined' ? navigator.onLine : true);
  const [settingsOpen, setSettingsOpen] = useState(false);
  const [toast, setToast] = useState('');
  const [selProgram, setSelProgram] = useState<string | null>(null);
  const [gymOn, setGymOn] = useState(false);
  const [weightInput, setWeightInput] = useState('');
  const [exInput, setExInput] = useState('');
  const [detInput, setDetInput] = useState('');
  const [busyLog, setBusyLog] = useState(false);
  const [exQuery, setExQuery] = useState('');
  const [exMuscle, setExMuscle] = useState<MuscleId | 'all'>('all');
  const [daySel, setDaySel] = useState<number>(() => (new Date().getDay() + 6) % 7);
  const [daysAnimated, setDaysAnimated] = useState(0);
  const [profile, setProfile] = useState<ProfileData | null>(() => readCache()?.profile ?? null);
  const [pf, setPf] = useState({ full_name: '', email: '', phone: '', birth_date: '', gender: '', notes: '' });
  const [profSaving, setProfSaving] = useState(false);
  const [profOk, setProfOk] = useState(false);
  const [profMsg, setProfMsg] = useState<string | null>(null);

  useEffect(() => {
    if (profile) {
      setPf({
        full_name: profile.full_name ?? '',
        email: profile.email ?? '',
        phone: profile.phone ?? '',
        birth_date: profile.birth_date ?? '',
        gender: profile.gender ?? '',
        notes: profile.notes ?? '',
      });
    }
  }, [profile]);

  useEffect(() => {
    document.documentElement.lang = lang;
    document.documentElement.dir = isRtl ? 'rtl' : 'ltr';
    try {
      localStorage.setItem('gf_lang', lang);
    } catch {
      /* ignore */
    }
  }, [lang, isRtl]);

  useEffect(() => {
    const on = () => setOnline(true);
    const off = () => setOnline(false);
    window.addEventListener('online', on);
    window.addEventListener('offline', off);
    return () => {
      window.removeEventListener('online', on);
      window.removeEventListener('offline', off);
    };
  }, []);

  useEffect(() => {
    if (!toast) return;
    const id = setTimeout(() => setToast(''), 4000);
    return () => clearTimeout(id);
  }, [toast]);

  // Animated days counter
  useEffect(() => {
    const target = sub?.days_remaining ?? 0;
    if (target <= 0) {
      setDaysAnimated(Math.max(0, target));
      return;
    }
    const start = performance.now();
    let raf = 0;
    const step = (now: number) => {
      const p = Math.min(1, (now - start) / 800);
      setDaysAnimated(Math.round(target * (1 - Math.pow(1 - p, 3))));
      if (p < 1) raf = requestAnimationFrame(step);
    };
    raf = requestAnimationFrame(step);
    return () => cancelAnimationFrame(raf);
  }, [sub?.days_remaining, sub?.first_name]);

  function saveCache(payload: CachePayload) {
    try {
      localStorage.setItem('gf_cache_v1', JSON.stringify(payload));
    } catch {
      /* ignore */
    }
  }

  async function loadAll(idValue: string, useDemo: boolean, quiet = false) {
    const value = idValue.trim();
    if (!value && !useDemo) return;
    setLoading(true);
    if (!quiet) setError('');
    try {
      if (useDemo || !sb) {
        setDemo(true);
        setSub(DEMO_SUB);
        setProgress(DEMO_PROGRESS);
        setPrograms(DEMO_PROGRAMS);
        setClasses(DEMO_CLASSES);
        setBooked({ 'demo-c1': 17, 'demo-c2': 15 });
        setProfile(DEMO_PROFILE);
        try {
          localStorage.setItem('gf_id', value || 'demo');
        } catch {
          /* ignore */
        }
        saveCache({
          sub: DEMO_SUB,
          progress: DEMO_PROGRESS,
          programs: DEMO_PROGRAMS,
          classes: DEMO_CLASSES,
          booked: { 'demo-c1': 17, 'demo-c2': 15 },
          profile: DEMO_PROFILE,
        });
        setScreen('app');
        return;
      }
      const { data, error: err } = await sb.rpc('check_subscription', { p_identifier: value });
      if (err || !data || (data as SubResult[]).length === 0) {
        if (!quiet) setError(t.notFound);
        return;
      }
      const found = (data as SubResult[])[0];
      setDemo(false);
      setSub(found);
      try {
        localStorage.setItem('gf_id', value);
      } catch {
        /* ignore */
      }
      setIdentifier(value);

      const { data: progs } = await sb
        .from('programs')
        .select('id,plan_id,title_en,title_fr,body_en,body_fr')
        .eq('is_active', true)
        .is('deleted_at', null)
        .order('sort_order', { ascending: true });
      const progRows = ((progs ?? []) as ProgramRow[]).filter(
        (p) => !p.plan_id || !found.plan_id || p.plan_id === found.plan_id,
      );
      setPrograms(progRows);

      let progData: Progress | null = null;
      let profData: ProfileData | null = null;
      const { data: prog } = await sb.rpc('member_progress', { p_identifier: value });
      if (prog) {
        progData = prog as Progress;
        setProgress(progData);
      }

      const { data: prof } = await sb.rpc('member_profile', { p_identifier: value });
      if (prof) {
        profData = prof as ProfileData;
        setProfile(profData);
      }

      let mapped: GymClass[] = [];
      let counts: Record<string, number> = {};
      try {
        const [{ data: cls }, { data: trs }] = await Promise.all([
          sb
            .from('classes')
            .select('id,trainer_id,title_fr,title_en,day_of_week,start_time,end_time,capacity,room')
            .eq('is_active', true)
            .is('deleted_at', null),
          sb.from('trainers').select('id,full_name').is('deleted_at', null),
        ]);
        const tmap = new Map<string, string>(
          ((trs ?? []) as { id: string; full_name: string }[]).map((x) => [x.id, x.full_name]),
        );
        mapped = (
          (cls ?? []) as {
            id: string;
            trainer_id: string | null;
            title_fr: string;
            title_en: string;
            day_of_week: number;
            start_time: string;
            end_time: string;
            capacity: number | null;
            room: string;
          }[]
        ).map((c) => ({
          id: c.id,
          titleFr: c.title_fr,
          titleEn: c.title_en,
          trainerName: (c.trainer_id && tmap.get(c.trainer_id)) || '',
          dayOfWeek: c.day_of_week,
          startTime: c.start_time,
          endTime: c.end_time,
          capacity: c.capacity,
          room: c.room ?? '',
        }));
        setClasses(mapped);
        counts = await fetchCounts(sb, mapped);
        setBooked(counts);
      } catch {
        /* schedule is best-effort */
      }
      saveCache({ sub: found, progress: progData, programs: progRows, classes: mapped, booked: counts, profile: profData });
      setScreen('app');
    } catch {
      if (!quiet) setError(t.notFound);
    } finally {
      setLoading(false);
    }
  }

  async function fetchCounts(client: NonNullable<typeof sb>, cls: GymClass[]) {
    const out: Record<string, number> = {};
    await Promise.all(
      cls.map(async (c) => {
        if (c.capacity == null || c.capacity <= 0) return;
        const date = nextClassDateISO(c.dayOfWeek);
        const titles = Array.from(new Set([c.titleFr, c.titleEn].filter(Boolean)));
        let total = 0;
        for (const title of titles) {
          const { data } = await client.rpc('class_booked_count', {
            p_class_title: title,
            p_booking_date: date,
          });
          if (typeof data === 'number') total += data;
        }
        out[c.id] = total;
      }),
    );
    return out;
  }

  // Auto-refresh once when the app opens with a saved identifier.
  const bootedRef = useRef(false);
  useEffect(() => {
    if (bootedRef.current) return;
    bootedRef.current = true;
    if (identifier && sb) {
      void loadAll(identifier, false, true);
    }
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, []);

  async function saveProfile() {
    setProfMsg(null);
    if (demo || !sb) {
      setProfile((prev) =>
        prev
          ? {
              ...prev,
              full_name: pf.full_name,
              email: pf.email || null,
              phone: pf.phone || null,
              birth_date: pf.birth_date || null,
              gender: pf.gender || null,
              notes: pf.notes,
            }
          : prev,
      );
      setProfOk(true);
      setProfMsg(t.profSaved);
      return;
    }
    setProfSaving(true);
    try {
      const { data, error: err } = await sb.rpc('update_my_profile', {
        p_identifier: identifier,
        p_full_name: pf.full_name.trim() || null,
        p_email: pf.email.trim() || null,
        p_phone: pf.phone.trim() || null,
        p_birth_date: pf.birth_date || null,
        p_gender: pf.gender || null,
        p_notes: pf.notes,
      });
      const res = data as (ProfileData & { ok?: boolean }) | null;
      if (err || !res || res.ok === false) {
        setProfOk(false);
        setProfMsg(t.profFail);
        return;
      }
      setProfile(res);
      setProfOk(true);
      setProfMsg(t.profSaved);
      if (res.full_name) {
        const first = res.full_name.split(' ')[0];
        setSub((s) => (s ? { ...s, first_name: first } : s));
      }
      if (res.phone && res.phone.trim() !== '') {
        setIdentifier(res.phone);
        try {
          localStorage.setItem('gf_id', res.phone);
        } catch {
          /* ignore */
        }
      }
    } catch {
      setProfOk(false);
      setProfMsg(t.profFail);
    } finally {
      setProfSaving(false);
    }
  }

  async function reloadProgress() {
    if (!sb || demo) return;
    const { data } = await sb.rpc('member_progress', { p_identifier: identifier });
    if (data) setProgress(data as Progress);
  }

  async function submitBody(e: FormEvent) {
    e.preventDefault();
    const w = parseFloat(weightInput.trim().replace(',', '.'));
    if (!w || w <= 0 || busyLog) return;
    setBusyLog(true);
    try {
      const entry = { log_date: new Date().toISOString().slice(0, 10), weight_kg: w, note: '' };
      if (demo || !sb) {
        setProgress((prev) =>
          prev ? { ...prev, body: [entry, ...prev.body] } : { body: [entry], workouts: [] },
        );
        setWeightInput('');
        return;
      }
      const { data } = await sb.rpc('log_body', { p_identifier: identifier, p_weight: w, p_note: '' });
      if (data === true) {
        setWeightInput('');
        await reloadProgress();
      }
    } finally {
      setBusyLog(false);
    }
  }

  async function submitWorkout(e: FormEvent) {
    e.preventDefault();
    if (!exInput.trim() || busyLog) return;
    setBusyLog(true);
    try {
      const entry = { log_date: new Date().toISOString().slice(0, 10), exercise: exInput.trim(), detail: detInput.trim() };
      if (demo || !sb) {
        setProgress((prev) =>
          prev ? { ...prev, workouts: [entry, ...prev.workouts] } : { body: [], workouts: [entry] },
        );
        setExInput('');
        setDetInput('');
        return;
      }
      const { data } = await sb.rpc('log_workout', {
        p_identifier: identifier,
        p_exercise: entry.exercise,
        p_detail: entry.detail,
      });
      if (data === true) {
        setExInput('');
        setDetInput('');
        await reloadProgress();
      }
    } finally {
      setBusyLog(false);
    }
  }

  async function bookClass(c: GymClass) {
    if (demo || !sb) {
      setBooked((prev) => ({ ...prev, [c.id]: (prev[c.id] ?? 0) + 1 }));
      setToast(t.bookedOk);
      return;
    }
    const date = nextClassDateISO(c.dayOfWeek);
    const { error } = await sb.from('trial_bookings').insert({
      kind: 'class',
      name: sub?.first_name ?? '',
      phone: identifier.replace(/\s/g, ''),
      email: '',
      message: '',
      class_title: c.titleFr || c.titleEn,
      booking_date: date,
      status: 'new',
    });
    if (!error) {
      setBooked((prev) => ({ ...prev, [c.id]: (prev[c.id] ?? 0) + 1 }));
      setToast(t.bookedOk);
    }
  }

  function logout() {
    try {
      localStorage.removeItem('gf_id');
      localStorage.removeItem('gf_cache_v1');
    } catch {
      /* ignore */
    }
    setSub(null);
    setProgress(null);
    setPrograms([]);
    setClasses([]);
    setBooked({});
    setIdentifier('');
    setGateInput('');
    setDemo(false);
    setScreen('gate');
    setSettingsOpen(false);
    setTab('home');
  }

  const fmtEnd = (iso: string) => {
    try {
      return new Intl.DateTimeFormat(LOCALES[lang], { dateStyle: 'medium' }).format(
        new Date(iso + 'T00:00:00'),
      );
    } catch {
      return iso;
    }
  };

  const statusMeta = (s: string) => {
    switch (s) {
      case 'active':
        return { label: t.statusActive, cls: 'status-active' };
      case 'frozen':
        return { label: t.statusFrozen, cls: 'status-frozen' };
      case 'expired':
        return { label: t.statusExpired, cls: 'status-expired' };
      default:
        return { label: t.statusNone, cls: 'status-none' };
    }
  };

  const prIdx = useMemo(() => {
    const best = new Map<string, number>();
    (progress?.workouts ?? []).forEach((w) => {
      const v = parseWeight(w.detail);
      const k = w.exercise.trim().toLowerCase();
      if (v > 0) best.set(k, Math.max(best.get(k) ?? 0, v));
    });
    const out = new Set<number>();
    const achieved = new Set<string>();
    (progress?.workouts ?? []).forEach((w, i) => {
      const k = w.exercise.trim().toLowerCase();
      const v = parseWeight(w.detail);
      if (v > 0 && v >= (best.get(k) ?? 0) && !achieved.has(k)) {
        out.add(i);
        achieved.add(k);
      }
    });
    return out;
  }, [progress]);

  const selProgramRow = selProgram ? programs.find((p) => p.id === selProgram) ?? null : null;

  const visibleExercises = useMemo(() => {
    const q = exQuery.trim().toLowerCase();
    return EXERCISES.filter((e) => {
      if (exMuscle !== 'all' && e.muscle !== exMuscle) return false;
      if (!q) return true;
      return (
        e.nameFr.toLowerCase().includes(q) ||
        e.nameEn.toLowerCase().includes(q) ||
        MUSCLES[e.muscle][lang].toLowerCase().includes(q) ||
        EQUIPMENT[e.equipment][lang].toLowerCase().includes(q)
      );
    });
  }, [exQuery, exMuscle, lang]);

  const dayClasses = classes.filter((c) => c.dayOfWeek === daySel);
  const dayName = (day: number) =>
    new Intl.DateTimeFormat(LOCALES[lang], { weekday: 'short', timeZone: 'UTC' }).format(
      new Date(Date.UTC(2024, 0, 1 + day)),
    );

  // -------------------------------------------------------------------------
  // Settings sheet (shared by gate + app)
  // -------------------------------------------------------------------------

  function SettingsSheet() {
    const [url, setUrl] = useState(cfg.url);
    const [key, setKey] = useState(cfg.anonKey);
    const [pairCode, setPairCode] = useState('');
    const [pairBusy, setPairBusy] = useState(false);
    const [pairOk, setPairOk] = useState(false);
    const [pairMsg, setPairMsg] = useState<string | null>(null);
    const [myQr, setMyQr] = useState('');
    useEffect(() => {
      let alive = true;
      if (cfg.url && cfg.anonKey) {
        void encryptPairing({
          url: cfg.url,
          anonKey: cfg.anonKey,
          gymName: cfg.gymName,
          phone: cfg.phone,
          whatsapp: cfg.whatsapp,
          facebook: cfg.facebook,
          instagram: cfg.instagram,
          maps: cfg.maps,
        })
          .then((v) => {
            if (alive) setMyQr(v);
          })
          .catch(() => {
            if (alive) setMyQr('');
          });
      } else {
        setMyQr('');
      }
      return () => {
        alive = false;
      };
    }, [cfg]);

    function applyPairing(pl: PairingPayload) {
      const next: MemberConfig = {
        url: pl.url.trim(),
        anonKey: pl.anonKey.trim(),
        gymName: pl.gymName,
        phone: pl.phone,
        whatsapp: pl.whatsapp,
        facebook: pl.facebook,
        instagram: pl.instagram,
        maps: pl.maps,
      };
      saveConfig(next);
      setCfg(next);
      setUrl(next.url);
      setKey(next.anonKey);
      setPairOk(true);
      setPairMsg(t.pairOk);
      window.setTimeout(() => setSettingsOpen(false), 1000);
    }
    return (
      <div className="settings-overlay" onClick={() => setSettingsOpen(false)}>
        <div
          className="settings-sheet"
          onClick={(e) => e.stopPropagation()}
          role="dialog"
          aria-label={t.settings}
        >
          <div style={{ display: 'flex', alignItems: 'center', justifyContent: 'space-between' }}>
            <div style={{ fontSize: 18, fontWeight: 900 }}>{t.gymSettings}</div>
            <button type="button" className="icon-btn" onClick={() => setSettingsOpen(false)}>
              ✕
            </button>
          </div>

          <div style={{ marginTop: 18 }}>
            <div className="muted" style={{ fontSize: 13, fontWeight: 700, marginBottom: 8 }}>
              📷 {t.pairTitle}
            </div>
            <button
              type="button"
              className="btn-primary btn-block"
              disabled={pairBusy}
              onClick={async () => {
                setPairBusy(true);
                setPairMsg(null);
                setPairOk(false);
                const res = await scanPairingQr();
                setPairBusy(false);
                if (res.status === 'ok') applyPairing(res.payload);
                else if (res.status === 'fail') setPairMsg(t.pairFail);
              }}
            >
              {pairBusy ? t.pairScanning : t.pairScan}
            </button>
            <div style={{ display: 'flex', gap: 8, marginTop: 10 }}>
              <input
                className="input-g"
                style={{ flex: 1, minWidth: 0, fontFamily: 'ui-monospace, monospace', fontSize: 13 }}
                value={pairCode}
                onChange={(e) => setPairCode(e.target.value)}
                placeholder={t.pairPastePh}
                aria-label={t.pairPastePh}
              />
              <button
                type="button"
                className="btn-ghost"
                onClick={async () => {
                  const pl = await decodePairingAny(pairCode);
                  if (pl) applyPairing(pl);
                  else {
                    setPairOk(false);
                    setPairMsg(t.pairFail);
                  }
                }}
              >
                {t.pairApply}
              </button>
            </div>
            {pairMsg &&
              (pairOk ? (
                <div className="toast-msg">{pairMsg}</div>
              ) : (
                <div className="error-box">{pairMsg}</div>
              ))}
            {myQr && (
              <div style={{ marginTop: 18, textAlign: 'center' }}>
                <div className="muted" style={{ fontSize: 13, fontWeight: 700, marginBottom: 8, textAlign: 'start' }}>
                  🖨️ {t.pairShow}
                </div>
                <QrBox value={myQr} />
                <div className="muted" style={{ fontSize: 12.5, marginTop: 8, lineHeight: 1.5 }}>
                  {t.pairShowHint}
                </div>
              </div>
            )}
          </div>

          <div style={{ marginTop: 16, display: 'flex', flexDirection: 'column', gap: 10 }}>
            <label className="muted" style={{ fontSize: 13, fontWeight: 700 }}>
              {t.supabaseUrl}
            </label>
            <input className="input-g" value={url} onChange={(e) => setUrl(e.target.value)} placeholder="https://….supabase.co" />
            <label className="muted" style={{ fontSize: 13, fontWeight: 700 }}>
              {t.anonKey}
            </label>
            <input className="input-g" value={key} onChange={(e) => setKey(e.target.value)} placeholder="eyJ…" />
            <div style={{ display: 'flex', gap: 8, marginTop: 6 }}>
              <button
                type="button"
                className="btn-primary"
                style={{ flex: 1 }}
                onClick={() => {
                  const next = { url: url.trim(), anonKey: key.trim() };
                  saveConfig(next);
                  setCfg(next);
                  setSettingsOpen(false);
                }}
              >
                {t.save}
              </button>
              <button
                type="button"
                className="btn-ghost"
                onClick={() => {
                  resetConfig();
                  setCfg(getConfig());
                  setUrl(getConfig().url);
                  setKey(getConfig().anonKey);
                }}
              >
                {t.resetDefaults}
              </button>
            </div>
          </div>

          <div style={{ marginTop: 18 }}>
            <div className="muted" style={{ fontSize: 13, fontWeight: 700, marginBottom: 8 }}>
              🌐 Language
            </div>
            <div className="chip-row">
              {(Object.keys(LANG_LABELS) as Lang[]).map((l) => (
                <button
                  key={l}
                  type="button"
                  className={`lang-btn${lang === l ? ' active' : ''}`}
                  onClick={() => setLangState(l)}
                >
                  {LANG_LABELS[l]}
                </button>
              ))}
            </div>
          </div>

          <div style={{ marginTop: 18 }}>
            <div className="muted" style={{ fontSize: 13, fontWeight: 700, marginBottom: 8 }}>
              🎨 {t.theme}
            </div>
            <div className="chip-row">
              <button
                type="button"
                className={`lang-btn${theme === 'dark' ? ' active' : ''}`}
                onClick={() => setTheme('dark')}
              >
                🌙 {t.themeDark}
              </button>
              <button
                type="button"
                className={`lang-btn${theme === 'light' ? ' active' : ''}`}
                onClick={() => setTheme('light')}
              >
                ☀️ {t.themeLight}
              </button>
            </div>
          </div>

          {screen === 'app' && (
            <button
              type="button"
              className="btn-ghost btn-block"
              style={{ marginTop: 20, color: '#fca5a5', borderColor: 'rgba(248,113,113,.4)' }}
              onClick={logout}
            >
              {t.logout}
            </button>
          )}
          <div className="muted" style={{ textAlign: 'center', fontSize: 12, marginTop: 16 }}>
            GymFlow Member v1.4.0
          </div>
        </div>
      </div>
    );
  }

  // -------------------------------------------------------------------------
  // Gate screen
  // -------------------------------------------------------------------------

  if (screen === 'gate') {
    return (
      <div className="app-shell no-tabbar" dir={isRtl ? 'rtl' : 'ltr'} data-theme={theme}>
        <div className="orb orb-1" />
        <div className="orb orb-2" />
        <div className="gate-wrap">
          <div className="logo-mark logo-glow">GF</div>
          <div className="gate-title">GymFlow</div>
          <div className="muted" style={{ fontSize: 15, maxWidth: 300 }}>
            {t.tagline}
          </div>

          {(cfg.gymName || cfg.phone || cfg.whatsapp) && (
            <div className="card-g" style={{ marginTop: 18, width: '100%', textAlign: 'center' }}>
              <div className="muted" style={{ fontSize: 12.5, fontWeight: 700 }}>
                🔗 {t.connGym}
              </div>
              {cfg.gymName && (
                <div style={{ fontSize: 18, fontWeight: 900, marginTop: 2 }}>{cfg.gymName}</div>
              )}
              <div className="chip-row" style={{ justifyContent: 'center', marginTop: 10 }}>
                {cfg.phone && (
                  <a className="chip-g" href={`tel:${cfg.phone}`} style={{ textDecoration: 'none' }}>
                    📞 {cfg.phone}
                  </a>
                )}
                {cfg.whatsapp && (
                  <a
                    className="chip-g"
                    href={`https://wa.me/${cfg.whatsapp.replace(/[^0-9]/g, '')}`}
                    target="_blank"
                    rel="noreferrer"
                    style={{ textDecoration: 'none' }}
                  >
                    💬 WhatsApp
                  </a>
                )}
                {cfg.facebook && (
                  <a className="chip-g" href={cfg.facebook} target="_blank" rel="noreferrer" style={{ textDecoration: 'none' }}>
                    👍 Facebook
                  </a>
                )}
                {cfg.instagram && (
                  <a className="chip-g" href={cfg.instagram} target="_blank" rel="noreferrer" style={{ textDecoration: 'none' }}>
                    📸 Instagram
                  </a>
                )}
                {cfg.maps && (
                  <a className="chip-g" href={cfg.maps} target="_blank" rel="noreferrer" style={{ textDecoration: 'none' }}>
                    📍 Maps
                  </a>
                )}
              </div>
            </div>
          )}

          <div className="lang-row">
            {(Object.keys(LANG_LABELS) as Lang[]).map((l) => (
              <button
                key={l}
                type="button"
                className={`lang-btn${lang === l ? ' active' : ''}`}
                onClick={() => setLangState(l)}
              >
                {LANG_LABELS[l]}
              </button>
            ))}
          </div>

          <div className="gate-card card-g" style={{ marginTop: 22 }}>
            <form
              onSubmit={(e) => {
                e.preventDefault();
                void loadAll(gateInput, false);
              }}
              className="form-col"
            >
              <input
                className="input-g"
                type="text"
                inputMode="tel"
                autoComplete="tel"
                placeholder={t.enterPhone}
                value={gateInput}
                onChange={(e) => setGateInput(e.target.value)}
                aria-label={t.enterPhone}
              />
              <button type="submit" className="btn-primary btn-block" disabled={loading || !gateInput.trim()}>
                {loading ? t.checking : t.enter}
              </button>
            </form>
            {error && <div className="error-box">{error}</div>}
            <button
              type="button"
              className="btn-ghost btn-block"
              style={{ marginTop: 12 }}
              onClick={() => void loadAll('demo', true)}
            >
              ✨ {t.demoBtn}
            </button>
          </div>

          <button
            type="button"
            className="btn-ghost"
            style={{ marginTop: 18 }}
            onClick={() => setSettingsOpen(true)}
          >
            <IconGear /> {t.settings}
          </button>
        </div>
        {settingsOpen && <SettingsSheet />}
      </div>
    );
  }

  // -------------------------------------------------------------------------
  // App screens
  // -------------------------------------------------------------------------

  const meta = sub ? statusMeta(sub.status) : null;
  const weightDelta =
    progress && progress.body.length > 1
      ? Number(progress.body[0].weight_kg) - Number(progress.body[progress.body.length - 1].weight_kg)
      : null;

  return (
    <div className="app-shell" dir={isRtl ? 'rtl' : 'ltr'} data-theme={theme}>
      <div className="orb orb-1" />
      <div className="orb orb-2" />
      {!online && <div className="offline-banner">📴 {t.offlineCached}</div>}
      {toast && <div className="toast-msg">{toast}</div>}

      {tab === 'home' && sub && meta && (
        <div>
          <div className="hub-head">
            <div className="avatar-g">{initials(sub.first_name)}</div>
            <div style={{ flex: 1, minWidth: 0 }}>
              <div className="muted" style={{ fontSize: 13, fontWeight: 700 }}>
                {new Date().getHours() < 12 ? t.greetMorning : new Date().getHours() < 18 ? t.greetAfternoon : t.greetEvening}
              </div>
              <div style={{ fontSize: 20, fontWeight: 900, overflow: 'hidden', textOverflow: 'ellipsis', whiteSpace: 'nowrap', letterSpacing: -0.3 }}>
                {sub.first_name}
              </div>
              <span className={`status-chip ${meta.cls}`}>{meta.label}</span>
            </div>
            <button type="button" className="icon-btn" onClick={() => void loadAll(identifier, demo, true)} aria-label={t.retry}>
              <IconRefresh />
            </button>
            <button type="button" className="icon-btn" onClick={() => setSettingsOpen(true)} aria-label={t.settings}>
              <IconGear />
            </button>
          </div>

          {sub.days_remaining !== null && sub.status !== 'none' && (
            <div className="card-g rise" style={{ textAlign: 'center' }}>
              {(() => {
                const C = 2 * Math.PI * 62;
                const pct = Math.min(1, Math.max(0, sub.days_remaining ?? 0) / 30);
                const col =
                  (sub.days_remaining ?? 0) <= 0
                    ? '#f87171'
                    : (sub.days_remaining ?? 0) <= 5
                      ? '#fbbf24'
                      : 'url(#ringGrad)';
                return (
                  <div className="days-ring-wrap">
                    <svg className="ring-svg" width="150" height="150" viewBox="0 0 150 150">
                      <defs>
                        <linearGradient id="ringGrad" x1="0" y1="0" x2="1" y2="1">
                          <stop offset="0%" stopColor="#0ea5e9" />
                          <stop offset="100%" stopColor="#22d3ee" />
                        </linearGradient>
                      </defs>
                      <circle className="ring-track" cx="75" cy="75" r="62" fill="none" strokeWidth="11" />
                      <circle
                        className="ring-fill"
                        cx="75"
                        cy="75"
                        r="62"
                        fill="none"
                        strokeWidth="11"
                        stroke={col}
                        strokeDasharray={C}
                        strokeDashoffset={C * (1 - pct)}
                      />
                    </svg>
                    <div className="days-ring-center">
                      <div style={{ fontSize: 42, fontWeight: 900, lineHeight: 1, fontVariantNumeric: 'tabular-nums' }}>
                        {Math.max(0, daysAnimated)}
                      </div>
                      <div className="muted" style={{ fontSize: 12.5, fontWeight: 700, marginTop: 3 }}>
                        {t.daysLeft}
                      </div>
                    </div>
                  </div>
                );
              })()}
              <div className="chip-row" style={{ justifyContent: 'center', marginTop: 14 }}>
                {sub.end_date && (
                  <span className="chip-g">
                    {t.endsOn} {fmtEnd(sub.end_date)}
                  </span>
                )}
                {(sub.plan_name_fr || sub.plan_name_en) && (
                  <span className="chip-g">
                    {t.yourPlan}: {localize(sub.plan_name_en ?? '', sub.plan_name_fr ?? '', lang)}
                  </span>
                )}
              </div>
            </div>
          )}

          <div className="stat-grid rise" style={{ animationDelay: '0.05s' }}>
            {sub.sessions_left !== null && sub.sessions_left !== undefined && (
              <div className="stat-box">
                <div className="num">{sub.sessions_left}</div>
                <div className="lbl">{t.sessionsLeft}</div>
              </div>
            )}
            {sub.visits_30d !== null && sub.visits_30d !== undefined && (
              <div className="stat-box">
                <div className="num">{sub.visits_30d}</div>
                <div className="lbl">{t.visits30}</div>
              </div>
            )}
            {sub.last_visit && (
              <div className="stat-box">
                <div style={{ fontSize: 16, fontWeight: 900 }}>{fmtEnd(sub.last_visit)}</div>
                <div className="lbl">{t.lastVisit}</div>
              </div>
            )}
          </div>

          {sub.member_code && (
            <div className="card-g ticket-card rise" style={{ textAlign: 'center', animationDelay: '0.1s' }}>
              <QrBox value={sub.member_code} />
              <div className="ticket-perf">
                <div style={{ fontFamily: 'ui-monospace, monospace', fontWeight: 900, fontSize: 22, letterSpacing: 3 }}>
                  {sub.member_code}
                </div>
                <div className="muted" style={{ fontSize: 13, marginTop: 4 }}>
                  {t.showAtDesk}
                </div>
              </div>
            </div>
          )}

          {sub.payment_link && (
            <a
              className="btn-primary btn-block"
              style={{ marginTop: 16 }}
              href={sub.payment_link}
              target="_blank"
              rel="noopener noreferrer"
            >
              💳 {t.payRenew}
            </a>
          )}

          <div className="card-g rise" style={{ animationDelay: '0.18s' }}>
            <h3>⚖️ {t.bodyTitle}</h3>
            <form className="form-row" onSubmit={submitBody}>
              <input
                className="input-g"
                type="text"
                inputMode="decimal"
                placeholder={t.weightLabel}
                value={weightInput}
                onChange={(e) => setWeightInput(e.target.value)}
                aria-label={t.weightLabel}
              />
              <button type="submit" className="btn-primary" disabled={busyLog}>
                {t.addWeight}
              </button>
            </form>
            {!progress || progress.body.length === 0 ? (
              <div className="muted" style={{ fontSize: 13.5, marginTop: 12 }}>
                {t.noBody}
              </div>
            ) : (
              <>
                <div className="log-list">
                  {progress.body.slice(0, 5).map((b, i) => (
                    <span className="log-line" key={i}>
                      {b.log_date} · {Number(b.weight_kg).toFixed(1)} kg{b.note ? ` · ${b.note}` : ''}
                    </span>
                  ))}
                </div>
                {weightDelta !== null && Math.abs(weightDelta) >= 0.05 && (
                  <div className="muted" style={{ fontSize: 12.5, marginTop: 10, fontWeight: 700 }}>
                    {weightDelta > 0 ? '+' : ''}
                    {weightDelta.toFixed(1)} kg {t.weightDelta}
                  </div>
                )}
              </>
            )}
          </div>

          <div className="card-g rise" style={{ animationDelay: '0.26s' }}>
            <h3>🏋️ {t.workoutTitle}</h3>
            <form className="form-col" onSubmit={submitWorkout}>
              <input
                className="input-g"
                placeholder={t.exerciseLabel}
                value={exInput}
                onChange={(e) => setExInput(e.target.value)}
                aria-label={t.exerciseLabel}
              />
              <div className="form-row">
                <input
                  className="input-g"
                  placeholder={t.detailLabel}
                  value={detInput}
                  onChange={(e) => setDetInput(e.target.value)}
                  aria-label={t.detailLabel}
                />
                <button type="submit" className="btn-primary" disabled={busyLog}>
                  {t.logWorkout}
                </button>
              </div>
            </form>
            {!progress || progress.workouts.length === 0 ? (
              <div className="muted" style={{ fontSize: 13.5, marginTop: 12 }}>
                {t.noWorkouts}
              </div>
            ) : (
              <div className="log-list">
                {progress.workouts.slice(0, 6).map((w, i) => (
                  <span className="log-line" key={i}>
                    {w.log_date} · {w.exercise}
                    {w.detail ? ` — ${w.detail}` : ''}
                    {prIdx.has(i) ? ` · 🏆 ${t.pr}` : ''}
                  </span>
                ))}
              </div>
            )}
          </div>

          <div className="card-g rise" style={{ animationDelay: '0.34s' }}>
            <h3>🪪 {t.profTitle}</h3>
            <div className="muted" style={{ fontSize: 13, lineHeight: 1.55 }}>
              {t.profHint}
            </div>
            <div className="form-col" style={{ marginTop: 12 }}>
              <input
                className="input-g"
                value={pf.full_name}
                onChange={(e) => setPf({ ...pf, full_name: e.target.value })}
                placeholder={t.profName}
                aria-label={t.profName}
              />
              <input
                className="input-g"
                type="email"
                inputMode="email"
                autoComplete="email"
                value={pf.email}
                onChange={(e) => setPf({ ...pf, email: e.target.value })}
                placeholder={t.profEmail}
                aria-label={t.profEmail}
              />
              <input
                className="input-g"
                type="tel"
                inputMode="tel"
                autoComplete="tel"
                value={pf.phone}
                onChange={(e) => setPf({ ...pf, phone: e.target.value })}
                placeholder={t.profPhone}
                aria-label={t.profPhone}
              />
              <input
                className="input-g"
                type="date"
                value={pf.birth_date}
                onChange={(e) => setPf({ ...pf, birth_date: e.target.value })}
                aria-label={t.profBirth}
              />
              <div className="chip-row" role="group" aria-label={t.profGender}>
                {(
                  [
                    ['', t.profGenderNone],
                    ['male', t.profMale],
                    ['female', t.profFemale],
                    ['other', t.profOther],
                  ] as [string, string][]
                ).map(([g, lbl]) => (
                  <button
                    key={g || 'none'}
                    type="button"
                    className={`chip-filter${pf.gender === g ? ' active' : ''}`}
                    onClick={() => setPf({ ...pf, gender: g })}
                  >
                    {lbl}
                  </button>
                ))}
              </div>
              <input
                className="input-g"
                value={pf.notes}
                onChange={(e) => setPf({ ...pf, notes: e.target.value })}
                placeholder={t.profNotes}
                aria-label={t.profNotes}
              />
              <button
                type="button"
                className="btn-primary btn-block"
                disabled={profSaving}
                onClick={() => void saveProfile()}
              >
                {profSaving ? '…' : t.save}
              </button>
              {profMsg &&
                (profOk ? (
                  <div className="toast-msg">{profMsg}</div>
                ) : (
                  <div className="error-box">{profMsg}</div>
                ))}
            </div>
          </div>
        </div>
      )}

      {tab === 'programs' && (
        <div>
          <div className="section-title">{t.programs}</div>
          {selProgramRow ? (
            <div className="card-g">
              {gymOn ? (
                <GymMode
                  title={localize(selProgramRow.title_en, selProgramRow.title_fr, lang)}
                  lines={localize(selProgramRow.body_en, selProgramRow.body_fr, lang)
                    .split('\n')
                    .map((s) => s.trim())
                    .filter(Boolean)}
                  t={t}
                  onClose={() => setGymOn(false)}
                />
              ) : (
                <>
                  <h3>{localize(selProgramRow.title_en, selProgramRow.title_fr, lang)}</h3>
                  <p className="program-lines">
                    {localize(selProgramRow.body_en, selProgramRow.body_fr, lang)}
                  </p>
                  <button
                    type="button"
                    className="btn-primary btn-block"
                    style={{ marginTop: 16 }}
                    onClick={() => setGymOn(true)}
                  >
                    ▶️ {t.startWorkout}
                  </button>
                  <button
                    type="button"
                    className="btn-ghost btn-block"
                    style={{ marginTop: 10 }}
                    onClick={() => {
                      setSelProgram(null);
                      setGymOn(false);
                    }}
                  >
                    ← {t.programs}
                  </button>
                </>
              )}
            </div>
          ) : programs.length === 0 ? (
            <div className="card-g muted" style={{ textAlign: 'center' }}>
              {t.noPrograms}
            </div>
          ) : (
            programs.map((p, pIdx) => (
              <button
                key={p.id}
                type="button"
                className="card-g rise"
                style={{ width: '100%', textAlign: isRtl ? 'right' : 'left', cursor: 'pointer', color: 'var(--text)', fontFamily: 'inherit', animationDelay: `${Math.min(pIdx, 8) * 0.06}s` }}
                onClick={() => {
                  setSelProgram(p.id);
                  setGymOn(false);
                }}
              >
                <div style={{ fontWeight: 900, fontSize: 16 }}>
                  {localize(p.title_en, p.title_fr, lang)}
                </div>
                <div
                  className="muted"
                  style={{
                    fontSize: 13,
                    marginTop: 6,
                    display: '-webkit-box',
                    WebkitLineClamp: 2,
                    WebkitBoxOrient: 'vertical',
                    overflow: 'hidden',
                    whiteSpace: 'pre-line',
                  }}
                >
                  {localize(p.body_en, p.body_fr, lang)}
                </div>
              </button>
            ))
          )}
        </div>
      )}

      {tab === 'exercises' && (
        <div>
          <div className="section-title">{t.exercises}</div>
          <div className="form-row" style={{ marginTop: 10 }}>
            <input
              className="input-g"
              placeholder={t.exSearch}
              value={exQuery}
              onChange={(e) => setExQuery(e.target.value)}
              aria-label={t.exSearch}
            />
            <span className="icon-btn" style={{ width: 48, height: 48 }}>
              <IconSearch />
            </span>
          </div>
          <div className="chips-scroll" style={{ marginTop: 8 }}>
            <button
              type="button"
              className={`chip-filter${exMuscle === 'all' ? ' active' : ''}`}
              onClick={() => setExMuscle('all')}
            >
              {t.exAll}
            </button>
            {(Object.keys(MUSCLES) as MuscleId[]).map((m) => (
              <button
                key={m}
                type="button"
                className={`chip-filter${exMuscle === m ? ' active' : ''}`}
                onClick={() => setExMuscle(m)}
              >
                {MUSCLES[m][lang]}
              </button>
            ))}
          </div>
          {visibleExercises.map((e, eIdx) => (
            <div className="ex-row rise" key={e.nameEn + e.muscle} style={{ animationDelay: `${Math.min(eIdx, 10) * 0.04}s` }}>
              <div style={{ flex: 1, minWidth: 0 }}>
                <div style={{ fontWeight: 800, fontSize: 15 }}>{localize(e.nameEn, e.nameFr, lang)}</div>
                <div className="muted" style={{ fontSize: 12.5, marginTop: 2 }}>
                  {MUSCLES[e.muscle][lang]} · {EQUIPMENT[e.equipment][lang]}
                </div>
              </div>
            </div>
          ))}
        </div>
      )}

      {tab === 'schedule' && (
        <div>
          <div className="section-title">{t.schedule}</div>
          <div className="chips-scroll" style={{ marginTop: 8 }}>
            {[0, 1, 2, 3, 4, 5, 6].map((d) => (
              <button
                key={d}
                type="button"
                className={`chip-filter${daySel === d ? ' active' : ''}`}
                onClick={() => setDaySel(d)}
              >
                {dayName(d)}
              </button>
            ))}
          </div>
          {dayClasses.length === 0 ? (
            <div className="card-g muted" style={{ textAlign: 'center' }}>
              {t.noClasses}
            </div>
          ) : (
            dayClasses.map((c, cIdx) => {
              const bookedN = booked[c.id];
              const left = c.capacity != null && bookedN !== undefined ? c.capacity - bookedN : null;
              return (
                <div className="class-row-g rise" key={c.id} style={{ animationDelay: `${Math.min(cIdx, 8) * 0.06}s` }}>
                  <div style={{ display: 'flex', justifyContent: 'space-between', alignItems: 'baseline', gap: 10 }}>
                    <div style={{ fontWeight: 900, fontSize: 16 }}>
                      {localize(c.titleEn, c.titleFr, lang)}
                    </div>
                    <div className="muted" style={{ fontWeight: 800, fontSize: 13, whiteSpace: 'nowrap' }}>
                      {fmtTime(c.startTime)}–{fmtTime(c.endTime)}
                    </div>
                  </div>
                  <div className="chip-row" style={{ marginTop: 10 }}>
                    {c.trainerName && <span className="chip-g">👤 {c.trainerName}</span>}
                    {c.room && <span className="chip-g">📍 {c.room}</span>}
                    {c.capacity != null && c.capacity > 0 && left !== null && (
                      <span
                        className="chip-g"
                        style={{ color: left <= 0 ? '#fca5a5' : '#86efac' }}
                      >
                        {left <= 0 ? t.full : `${left} ${t.spotsLeft}`}
                      </span>
                    )}
                  </div>
                  <button
                    type="button"
                    className="btn-primary btn-block"
                    style={{ marginTop: 12 }}
                    disabled={left !== null && left <= 0}
                    onClick={() => void bookClass(c)}
                  >
                    {t.bookClass}
                  </button>
                </div>
              );
            })
          )}
        </div>
      )}

      <nav className="tabbar">
        <button type="button" className={`tabbtn${tab === 'home' ? ' active' : ''}`} onClick={() => setTab('home')}>
          <IconHome />
          {t.home}
        </button>
        <button type="button" className={`tabbtn${tab === 'programs' ? ' active' : ''}`} onClick={() => setTab('programs')}>
          <IconList />
          {t.programs}
        </button>
        <button type="button" className={`tabbtn${tab === 'exercises' ? ' active' : ''}`} onClick={() => setTab('exercises')}>
          <IconDumbbell />
          {t.exercises}
        </button>
        <button type="button" className={`tabbtn${tab === 'schedule' ? ' active' : ''}`} onClick={() => setTab('schedule')}>
          <IconCalendar />
          {t.schedule}
        </button>
      </nav>

      {settingsOpen && <SettingsSheet />}
    </div>
  );
}
