export type Lang = 'fr' | 'en' | 'ar' | 'es' | 'de';

// ---------------------------------------------------------------------------
// Built-in exercise library (steal from workout-cool / wger): names in FR/EN,
// muscle groups + equipment localized in 5 languages.
// ---------------------------------------------------------------------------

export type MuscleId = 'chest' | 'back' | 'legs' | 'glutes' | 'shoulders' | 'arms' | 'core' | 'cardio';
export type EquipmentId = 'bodyweight' | 'barbell' | 'dumbbell' | 'machine' | 'cable' | 'kettlebell';

type Labels = Record<Lang, string>;

export const MUSCLES: Record<MuscleId, Labels> = {
  chest: { fr: 'Pectoraux', en: 'Chest', ar: 'الصدر', es: 'Pecho', de: 'Brust' },
  back: { fr: 'Dos', en: 'Back', ar: 'الظهر', es: 'Espalda', de: 'Rücken' },
  legs: { fr: 'Jambes', en: 'Legs', ar: 'الأرجل', es: 'Piernas', de: 'Beine' },
  glutes: { fr: 'Fessiers', en: 'Glutes', ar: 'الأرداف', es: 'Glúteos', de: 'Gesäß' },
  shoulders: { fr: 'Épaules', en: 'Shoulders', ar: 'الأكتاف', es: 'Hombros', de: 'Schultern' },
  arms: { fr: 'Bras', en: 'Arms', ar: 'الأذرع', es: 'Brazos', de: 'Arme' },
  core: { fr: 'Abdos / Core', en: 'Core', ar: 'البطن', es: 'Core', de: 'Core' },
  cardio: { fr: 'Cardio', en: 'Cardio', ar: 'كارديو', es: 'Cardio', de: 'Ausdauer' },
};

export const EQUIPMENT: Record<EquipmentId, Labels> = {
  bodyweight: { fr: 'Poids du corps', en: 'Bodyweight', ar: 'وزن الجسم', es: 'Peso corporal', de: 'Körpergewicht' },
  barbell: { fr: 'Barre', en: 'Barbell', ar: 'بار', es: 'Barra', de: 'Langhantel' },
  dumbbell: { fr: 'Haltères', en: 'Dumbbells', ar: 'دامبلز', es: 'Mancuernas', de: 'Kurzhanteln' },
  machine: { fr: 'Machine', en: 'Machine', ar: 'جهاز', es: 'Máquina', de: 'Maschine' },
  cable: { fr: 'Poulie', en: 'Cable', ar: 'كابل', es: 'Polea', de: 'Kabelzug' },
  kettlebell: { fr: 'Kettlebell', en: 'Kettlebell', ar: 'كتل بيل', es: 'Kettlebell', de: 'Kettlebell' },
};

export interface Exercise {
  nameFr: string;
  nameEn: string;
  muscle: MuscleId;
  equipment: EquipmentId;
}

export const EXERCISES: Exercise[] = [
  // Chest
  { nameFr: 'Pompes', nameEn: 'Push-ups', muscle: 'chest', equipment: 'bodyweight' },
  { nameFr: 'Développé couché', nameEn: 'Bench press', muscle: 'chest', equipment: 'barbell' },
  { nameFr: 'Développé incliné haltères', nameEn: 'Incline dumbbell press', muscle: 'chest', equipment: 'dumbbell' },
  { nameFr: 'Écartés à la poulie', nameEn: 'Cable fly', muscle: 'chest', equipment: 'cable' },
  { nameFr: 'Dips', nameEn: 'Dips', muscle: 'chest', equipment: 'bodyweight' },
  // Back
  { nameFr: 'Tractions', nameEn: 'Pull-ups', muscle: 'back', equipment: 'bodyweight' },
  { nameFr: 'Soulevé de terre', nameEn: 'Deadlift', muscle: 'back', equipment: 'barbell' },
  { nameFr: 'Rowing barre', nameEn: 'Barbell row', muscle: 'back', equipment: 'barbell' },
  { nameFr: 'Rowing haltère un bras', nameEn: 'One-arm dumbbell row', muscle: 'back', equipment: 'dumbbell' },
  { nameFr: 'Tirage vertical', nameEn: 'Lat pulldown', muscle: 'back', equipment: 'machine' },
  // Legs
  { nameFr: 'Squat', nameEn: 'Squat', muscle: 'legs', equipment: 'barbell' },
  { nameFr: 'Presse à cuisses', nameEn: 'Leg press', muscle: 'legs', equipment: 'machine' },
  { nameFr: 'Fentes', nameEn: 'Lunges', muscle: 'legs', equipment: 'dumbbell' },
  { nameFr: 'Curl jambière', nameEn: 'Leg curl', muscle: 'legs', equipment: 'machine' },
  { nameFr: 'Mollets debout', nameEn: 'Standing calf raises', muscle: 'legs', equipment: 'machine' },
  // Glutes
  { nameFr: 'Hip thrust', nameEn: 'Hip thrust', muscle: 'glutes', equipment: 'barbell' },
  { nameFr: 'Pont fessier', nameEn: 'Glute bridge', muscle: 'glutes', equipment: 'bodyweight' },
  { nameFr: 'Fentes bulgares', nameEn: 'Bulgarian split squat', muscle: 'glutes', equipment: 'dumbbell' },
  // Shoulders
  { nameFr: 'Développé militaire', nameEn: 'Overhead press', muscle: 'shoulders', equipment: 'barbell' },
  { nameFr: 'Élévations latérales', nameEn: 'Lateral raises', muscle: 'shoulders', equipment: 'dumbbell' },
  { nameFr: 'Tirage visage', nameEn: 'Face pull', muscle: 'shoulders', equipment: 'cable' },
  { nameFr: 'Shrugs haltères', nameEn: 'Dumbbell shrugs', muscle: 'shoulders', equipment: 'dumbbell' },
  // Arms
  { nameFr: 'Curl barre', nameEn: 'Barbell curl', muscle: 'arms', equipment: 'barbell' },
  { nameFr: 'Curl marteau', nameEn: 'Hammer curl', muscle: 'arms', equipment: 'dumbbell' },
  { nameFr: 'Poulie triceps', nameEn: 'Triceps pushdown', muscle: 'arms', equipment: 'cable' },
  { nameFr: 'Dips entre bancs', nameEn: 'Bench dips', muscle: 'arms', equipment: 'bodyweight' },
  // Core
  { nameFr: 'Planche', nameEn: 'Plank', muscle: 'core', equipment: 'bodyweight' },
  { nameFr: 'Crunch', nameEn: 'Crunches', muscle: 'core', equipment: 'bodyweight' },
  { nameFr: 'Twist russe', nameEn: 'Russian twist', muscle: 'core', equipment: 'dumbbell' },
  { nameFr: 'Relevés de jambes', nameEn: 'Leg raises', muscle: 'core', equipment: 'bodyweight' },
  // Cardio
  { nameFr: 'Burpees', nameEn: 'Burpees', muscle: 'cardio', equipment: 'bodyweight' },
  { nameFr: 'Montées de genoux', nameEn: 'Mountain climbers', muscle: 'cardio', equipment: 'bodyweight' },
  { nameFr: 'Jumping jacks', nameEn: 'Jumping jacks', muscle: 'cardio', equipment: 'bodyweight' },
  { nameFr: 'Swing kettlebell', nameEn: 'Kettlebell swing', muscle: 'cardio', equipment: 'kettlebell' },
];
