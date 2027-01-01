//! Tiny FR/EN/AR/ES localization helpers.
//! UI labels live in Slint (ternaries on `lang`: 0 = FR, 1 = EN, 2 = AR).
//! This module localizes Rust-side messages and formats money/dates.

/// Pick the French, English or Arabic string (lang: 0 = FR, 1 = EN, 2 = AR).
/// An empty Arabic string falls back to French.
pub fn pick(lang: i32, fr: &str, en: &str, ar: &str, es: &str) -> String {
    match lang {
        1 => en.to_string(),
        2 => {
            if ar.is_empty() {
                fr.to_string()
            } else {
                ar.to_string()
            }
        }
        3 => {
            if es.is_empty() {
                fr.to_string()
            } else {
                es.to_string()
            }
        }
        _ => fr.to_string(),
    }
}

/// Format an amount with thousands grouping, e.g. 48200 -> "48 200 DA".
pub fn fmt_money(amount: f64, currency: &str) -> String {
    let neg = amount < 0.0;
    let v = amount.abs();
    let int_part = v.trunc() as i64;
    let cents = ((v - int_part as f64) * 100.0).round() as i64;
    let grouped = group_digits(int_part);
    let prefix = if neg { "-" } else { "" };
    if cents == 0 {
        format!("{prefix}{grouped} {currency}")
    } else {
        format!("{prefix}{grouped}.{cents:02} {currency}")
    }
}

fn group_digits(mut n: i64) -> String {
    if n == 0 {
        return "0".to_string();
    }
    let mut parts: Vec<String> = Vec::new();
    while n > 0 {
        let chunk = n % 1000;
        parts.push(format!("{chunk:03}"));
        n /= 1000;
    }
    // Most significant group must not be zero padded.
    let top = parts.pop().unwrap();
    let top = top.trim_start_matches('0');
    let top = if top.is_empty() { "0" } else { top };
    let mut s = top.to_string();
    while let Some(p) = parts.pop() {
        s.push(' ');
        s.push_str(&p);
    }
    s
}

/// Localize a plan name by UI language.
pub fn plan_name(lang: i32, name_fr: &str, name_en: &str) -> String {
    pick(lang, name_fr, name_en, "", "")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pick_languages() {
        assert_eq!(pick(0, "FR", "EN", "AR", "ES"), "FR");
        assert_eq!(pick(1, "FR", "EN", "AR", "ES"), "EN");
        assert_eq!(pick(2, "FR", "EN", "AR", "ES"), "AR");
        assert_eq!(pick(3, "FR", "EN", "AR", "ES"), "ES");
        assert_eq!(pick(2, "FR", "EN", "", ""), "FR");
        assert_eq!(pick(3, "FR", "EN", "", ""), "FR");
    }

    #[test]
    fn lookup_dashboard() {
        assert_eq!(lookup(1, "Dashboard"), Some("Dashboard"));
        assert!(lookup(0, "Dashboard").is_some());
        assert_ne!(lookup(0, "Dashboard"), lookup(1, "Dashboard"));
        assert_eq!(lookup(3, "Dashboard"), Some("Panel"));
        assert_eq!(lookup(1, "no-such-key-xyz"), None);
    }

    #[test]
    fn money_grouping() {
        assert_eq!(fmt_money(48200.0, "DA"), "48 200 DA");
        assert_eq!(fmt_money(999.5, "DA"), "999.50 DA");
        assert_eq!(fmt_money(-1500.0, "DA"), "-1 500 DA");
        assert_eq!(fmt_money(0.0, "DA"), "0 DA");
    }
}

/// Key-based UI dictionary: the English string is the key.
/// Adding a language = one more match arm per entry (lang: 0=FR, 1=EN, 2=AR, 3=ES).
pub fn lookup(lang: i32, key: &str) -> Option<&'static str> {
    Some(match key {
        "" => match lang { 1 => "", 2 => "", 3 => "", _ => "Reste " },
        " days left" => match lang { 1 => " days left", 2 => " يومًا متبقيًا", 3 => " días restantes", _ => " jours" },
        "(none — select in Members)" => match lang { 1 => "(none — select in Members)", 2 => "(لا شيء — اختر من صفحة الأعضاء)", 3 => "(ninguna — selecciona en Miembros)", _ => "(aucun — sélectionnez dans Membres)" },
        "(then Save)" => match lang { 1 => "(then Save)", 2 => "(ثم احفظ)", 3 => "(luego Guardar)", _ => "(puis Enregistrer)" },
        "+ New member" => match lang { 1 => "+ New member", 2 => "+ عضو جديد", 3 => "+ Nuevo miembro", _ => "+ Nouveau membre" },
        "1) Create a project on supabase.com  2) SQL Editor: paste supabase/schema.sql then Run  3) Copy URL + keys (Settings → API) here." => match lang { 1 => "1) Create a project on supabase.com  2) SQL Editor: paste supabase/schema.sql then Run  3) Copy URL + keys (Settings → API) here.", 2 => "1) أنشئ مشروعًا على supabase.com  2) في محرر SQL: الصق supabase/schema.sql ثم Run  3) انسخ الرابط والمفاتيح (Settings → API) هنا.", 3 => "1) Crea un proyecto en supabase.com  2) Editor SQL: pega supabase/schema.sql y ejecútalo  3) Copia la URL y las claves (Settings → API) aquí.", _ => "1) Créez un projet sur supabase.com  2) SQL Editor : collez supabase/schema.sql puis Run  3) Copiez URL + clés (Settings → API) ici." },
        "100% offline" => match lang { 1 => "100% offline", 2 => "100% دون إنترنت", 3 => "100% sin conexión", _ => "100% hors ligne" },
        "A unique receipt number is generated automatically. Print it later from the history." => match lang { 1 => "A unique receipt number is generated automatically. Print it later from the history.", 2 => "يتم إنشاء رقم إيصال فريد تلقائيًا. يمكنك طباعته لاحقًا من السجل.", 3 => "Se genera automáticamente un número de recibo único. Imprímelo después desde el historial.", _ => "Un numéro de reçu unique est généré automatiquement. Imprimez-le ensuite depuis l'historique." },
        "Account status updated." => match lang { 1 => "Account status updated.", 2 => "تم تحديث حالة الحساب.", 3 => "Estado de la cuenta actualizado.", _ => "Statut du compte mis à jour." },
        "Active" => match lang { 1 => "Active", 2 => "نشط", 3 => "Activo", _ => "Actif" },
        "Active members" => match lang { 1 => "Active members", 2 => "الأعضاء النشطون", 3 => "Miembros activos", _ => "Membres actifs" },
        "Add" => match lang { 1 => "Add", 2 => "إضافة", 3 => "Añadir", _ => "Ajouter" },
        "Add a class with the form." => match lang { 1 => "Add a class with the form.", 2 => "أضف حصة بواسطة النموذج.", 3 => "Añade una clase con el formulario.", _ => "Ajoutez un cours avec le formulaire." },
        "Add a coach with the form." => match lang { 1 => "Add a coach with the form.", 2 => "أضف مدربًا بواسطة النموذج.", 3 => "Añade un entrenador con el formulario.", _ => "Ajoutez un coach avec le formulaire." },
        "Add a product" => match lang { 1 => "Add a product", 2 => "إضافة منتج", 3 => "Añadir producto", _ => "Ajouter un produit" },
        "Add a product with the form below." => match lang { 1 => "Add a product with the form below.", 2 => "أضف منتجًا بواسطة النموذج أدناه.", 3 => "Añade un producto con el formulario siguiente.", _ => "Ajoutez un produit avec le formulaire ci-dessous." },
        "Add class" => match lang { 1 => "Add class", 2 => "إضافة حصة", 3 => "Añadir clase", _ => "Ajouter le cours" },
        "Add coach" => match lang { 1 => "Add coach", 2 => "إضافة مدرب", 3 => "Añadir entrenador", _ => "Ajouter le coach" },
        "Add member" => match lang { 1 => "Add member", 2 => "إضافة عضو", 3 => "Añadir miembro", _ => "Ajouter le membre" },
        "Add plan" => match lang { 1 => "Add plan", 2 => "إضافة خطة", 3 => "Añadir plan", _ => "Ajouter la formule" },
        "Add your first member with the form on the right." => match lang { 1 => "Add your first member with the form on the right.", 2 => "أضف أول عضو بواسطة النموذج على اليمين.", 3 => "Añade tu primer miembro con el formulario de la derecha.", _ => "Ajoutez votre premier membre avec le formulaire à droite." },
        "Address" => match lang { 1 => "Address", 2 => "العنوان", 3 => "Dirección", _ => "Adresse" },
        "After this, only the sign-in screen will appear." => match lang { 1 => "After this, only the sign-in screen will appear.", 2 => "بعد ذلك، ستظهر شاشة تسجيل الدخول فقط.", 3 => "Después de esto, solo aparecerá la pantalla de inicio de sesión.", _ => "Ensuite, seul l'écran de connexion s'affichera." },
        "All subscriptions" => match lang { 1 => "All subscriptions", 2 => "كل الاشتراكات", 3 => "Todas las suscripciones", _ => "Tous les abonnements" },
        "Amount" => match lang { 1 => "Amount", 2 => "المبلغ", 3 => "Importe", _ => "Montant" },
        "Amount received (DZD)" => match lang { 1 => "Amount received (DZD)", 2 => "المبلغ المستلم (دج)", 3 => "Importe recibido (DZD)", _ => "Montant reçu (DA)" },
        "Announcement created (link Supabase to publish it on the website)." => match lang { 1 => "Announcement created (link Supabase to publish it on the website).", 2 => "تم إنشاء الإعلان (اربط Supabase لنشره على الموقع).", 3 => "Anuncio creado (vincula Supabase para publicarlo en la web).", _ => "Annonce créée (liez Supabase pour la publier sur le site)." },
        "Announcement created and synced." => match lang { 1 => "Announcement created and synced.", 2 => "تم إنشاء الإعلان ومزامنته.", 3 => "Anuncio creado y sincronizado.", _ => "Annonce créée et synchronisée." },
        "Announcements" => match lang { 1 => "Announcements", 2 => "الإعلانات", 3 => "Anuncios", _ => "Annonces" },
        "Announcements (shown on the website)" => match lang { 1 => "Announcements (shown on the website)", 2 => "الإعلانات (تظهر على الموقع)", 3 => "Anuncios (visibles en la web)", _ => "Annonces (visibles sur le site)" },
        "Attendance" => match lang { 1 => "Attendance", 2 => "الحضور", 3 => "Asistencia", _ => "Présences" },
        "Attendance — last 7 days" => match lang { 1 => "Attendance — last 7 days", 2 => "الحضور — آخر 7 أيام", 3 => "Asistencia — últimos 7 días", _ => "Présences — 7 derniers jours" },
        "Audit log" => match lang { 1 => "Audit log", 2 => "سجل التدقيق", 3 => "Registro de auditoría", _ => "Journal d'audit" },
        "Audit log (recent)" => match lang { 1 => "Audit log (recent)", 2 => "سجل التدقيق (الأحدث)", 3 => "Registro de auditoría (reciente)", _ => "Journal d'audit (récents)" },
        "Back" => match lang { 1 => "Back", 2 => "رجوع", 3 => "Atrás", _ => "Retour" },
        "Backup" => match lang { 1 => "Backup", 2 => "نسخة احتياطية", 3 => "Copia de seguridad", _ => "Sauvegarde" },
        "Backup restored successfully." => match lang { 1 => "Backup restored successfully.", 2 => "تمت استعادة النسخة الاحتياطية بنجاح.", 3 => "Copia de seguridad restaurada correctamente.", _ => "Sauvegarde restauree avec succes." },
        "Backup restored. Please sign in again." => match lang { 1 => "Backup restored. Please sign in again.", 2 => "تمت استعادة النسخة الاحتياطية. يرجى تسجيل الدخول من جديد.", 3 => "Copia restaurada. Inicia sesión de nuevo.", _ => "Sauvegarde restauree. Reconnectez-vous." },
        "Body (FR)" => match lang { 1 => "Body (FR)", 2 => "النص (FR)", 3 => "Texto (FR)", _ => "Texte (fr)" },
        "Bookings" => match lang { 1 => "Bookings", 2 => "الحجوزات", 3 => "Reservas", _ => "Réservations" },
        "CSV exports" => match lang { 1 => "CSV exports", 2 => "تصدير CSV", 3 => "Exportaciones CSV", _ => "Exports CSV" },
        "Cancel" => match lang { 1 => "Cancel", 2 => "إلغاء", 3 => "Cancelar", _ => "Annuler" },
        "Cancelled" => match lang { 1 => "Cancelled", 2 => "ملغي", 3 => "Cancelado", _ => "Annulé" },
        "Cart" => match lang { 1 => "Cart", 2 => "السلة", 3 => "Carrito", _ => "Panier" },
        "Cart is empty." => match lang { 1 => "Cart is empty.", 2 => "السلة فارغة.", 3 => "El carrito está vacío.", _ => "Le panier est vide." },
        "Cart is empty. Click + on a product." => match lang { 1 => "Cart is empty. Click + on a product.", 2 => "السلة فارغة. انقر على + بجانب منتج.", 3 => "El carrito está vacío. Haz clic en + en un producto.", _ => "Le panier est vide. Cliquez sur + sur un produit." },
        "Category" => match lang { 1 => "Category", 2 => "الفئة", 3 => "Categoría", _ => "Catégorie" },
        "Charge" => match lang { 1 => "Charge", 2 => "فوترة", 3 => "Cobrar", _ => "Encaisser" },
        "Charge and issue receipt" => match lang { 1 => "Charge and issue receipt", 2 => "فوتر واطبع الإيصال", 3 => "Cobrar y emitir recibo", _ => "Encaisser et générer le reçu" },
        "Charges will appear here." => match lang { 1 => "Charges will appear here.", 2 => "ستظهر الفواتير هنا.", 3 => "Los cobros aparecerán aquí.", _ => "Les encaissements apparaîtront ici." },
        "Check for updates" => match lang { 1 => "Check for updates", 2 => "التحقق من التحديثات", 3 => "Buscar actualizaciones", _ => "Vérifier les mises à jour" },
        "Check in" => match lang { 1 => "Check in", 2 => "تسجيل الحضور", 3 => "Registrar entrada", _ => "Valider la présence" },
        "Check in a member" => match lang { 1 => "Check in a member", 2 => "تسجيل حضور عضو", 3 => "Registrar entrada de un miembro", _ => "Enregistrer une présence" },
        "Check-ins today" => match lang { 1 => "Check-ins today", 2 => "حضور اليوم", 3 => "Entradas hoy", _ => "Présences aujourd'hui" },
        "Class" => match lang { 1 => "Class", 2 => "حصة", 3 => "Clase", _ => "Séance" },
        "Class added to the schedule." => match lang { 1 => "Class added to the schedule.", 2 => "تمت إضافة الحصة إلى الجدول.", 3 => "Clase añadida al horario.", _ => "Cours ajouté au planning." },
        "Class schedule" => match lang { 1 => "Class schedule", 2 => "جدول الحصص", 3 => "Horario de clases", _ => "Planning des cours" },
        "Click a member in the list." => match lang { 1 => "Click a member in the list.", 2 => "انقر على عضو في القائمة.", 3 => "Haz clic en un miembro de la lista.", _ => "Cliquez sur un membre dans la liste." },
        "Close the palette" => match lang { 1 => "Close the palette", 2 => "إغلاق لوحة الأوامر", 3 => "Cerrar el panel de comandos", _ => "Fermer la palette" },
        "Closed" => match lang { 1 => "Closed", 2 => "مغلق", 3 => "Cerrado", _ => "Fermé" },
        "Closes at" => match lang { 1 => "Closes at", 2 => "يُغلق على", 3 => "Cierra a las", _ => "Fermeture" },
        "Coach" => match lang { 1 => "Coach", 2 => "مدرب", 3 => "Entrenador", _ => "Coach" },
        "Coach added." => match lang { 1 => "Coach added.", 2 => "تمت إضافة المدرب.", 3 => "Entrenador añadido.", _ => "Coach ajouté." },
        "Coaches" => match lang { 1 => "Coaches", 2 => "المدربون", 3 => "Entrenadores", _ => "Coachs" },
        "Coaches & classes" => match lang { 1 => "Coaches & classes", 2 => "المدربون والحصص", 3 => "Entrenadores y clases", _ => "Coachs & cours" },
        "Code or phone..." => match lang { 1 => "Code or phone...", 2 => "الرمز أو الهاتف...", 3 => "Código o teléfono...", _ => "Code ou téléphone..." },
        "Command palette" => match lang { 1 => "Command palette", 2 => "لوحة الأوامر", 3 => "Panel de comandos", _ => "Palette de commandes" },
        "Compact display" => match lang { 1 => "Compact display", 2 => "العرض المضغوط", 3 => "Vista compacta", _ => "Affichage compact" },
        "Complete sale" => match lang { 1 => "Complete sale", 2 => "إتمام البيع", 3 => "Completar venta", _ => "Encaisser la vente" },
        "Connection successful." => match lang { 1 => "Connection successful.", 2 => "تم الاتصال بنجاح.", 3 => "Conexión correcta.", _ => "Connexion réussie." },
        "Create a new user below." => match lang { 1 => "Create a new user below.", 2 => "أنشئ مستخدمًا جديدًا أدناه.", 3 => "Crea un nuevo usuario abajo.", _ => "Créez un nouvel utilisateur ci-dessous." },
        "Create account and start" => match lang { 1 => "Create account and start", 2 => "إنشاء الحساب والبدء", 3 => "Crear cuenta y empezar", _ => "Créer le compte et commencer" },
        "Create an announcement with the form." => match lang { 1 => "Create an announcement with the form.", 2 => "أنشئ إعلانًا بواسطة النموذج.", 3 => "Crea un anuncio con el formulario.", _ => "Créez une annonce avec le formulaire." },
        "Create announcement" => match lang { 1 => "Create announcement", 2 => "إنشاء إعلان", 3 => "Crear anuncio", _ => "Créer l'annonce" },
        "Create backup" => match lang { 1 => "Create backup", 2 => "إنشاء نسخة احتياطية", 3 => "Crear copia de seguridad", _ => "Créer une sauvegarde" },
        "Create subscription" => match lang { 1 => "Create subscription", 2 => "إنشاء اشتراك", 3 => "Crear suscripción", _ => "Créer l'abonnement" },
        "Create user" => match lang { 1 => "Create user", 2 => "إنشاء مستخدم", 3 => "Crear usuario", _ => "Créer l'utilisateur" },
        "Currency" => match lang { 1 => "Currency", 2 => "العملة", 3 => "Moneda", _ => "Devise" },
        "Current status on the website: " => match lang { 1 => "Current status on the website: ", 2 => "الحالة الحالية على الموقع: ", 3 => "Estado actual en la web: ", _ => "État actuel sur le site : " },
        "DAYS" => match lang { 1 => "DAYS", 2 => "يوم", 3 => "DÍAS", _ => "JOURS" },
        "Dashboard" => match lang { 1 => "Dashboard", 2 => "لوحة التحكم", 3 => "Panel", _ => "Tableau de bord" },
        "Data refreshed." => match lang { 1 => "Data refreshed.", 2 => "تم تحديث البيانات.", 3 => "Datos actualizados.", _ => "Données actualisées." },
        "Data restored from Supabase. Welcome!" => match lang { 1 => "Data restored from Supabase. Welcome!", 2 => "تمت استعادة البيانات من Supabase. مرحبًا!", 3 => "Datos restaurados desde Supabase. ¡Bienvenido!", _ => "Données restaurées depuis Supabase. Bienvenue !" },
        "Day" => match lang { 1 => "Day", 2 => "اليوم", 3 => "Día", _ => "Jour" },
        "Delete member" => match lang { 1 => "Delete member", 2 => "حذف العضو", 3 => "Eliminar miembro", _ => "Supprimer le membre" },
        "Demo data loaded (plans, members, payments, check-ins)." => match lang { 1 => "Demo data loaded (plans, members, payments, check-ins).", 2 => "تم تحميل البيانات التجريبية (خطط، أعضاء، مدفوعات، حضور).", 3 => "Datos de demostración cargados (planes, miembros, pagos, entradas).", _ => "Donnees de demonstration chargees (plans, membres, paiements, presences)." },
        "Diagnostics report" => match lang { 1 => "Diagnostics report", 2 => "تقرير التشخيص", 3 => "Informe de diagnóstico", _ => "Rapport de diagnostic" },
        "Disable" => match lang { 1 => "Disable", 2 => "تعطيل", 3 => "Desactivar", _ => "Désactiver" },
        "Done" => match lang { 1 => "Done", 2 => "تم", 3 => "Hecho", _ => "Traité" },
        "Draft" => match lang { 1 => "Draft", 2 => "مسودة", 3 => "Borrador", _ => "Brouillon" },
        "Duration (days)" => match lang { 1 => "Duration (days)", 2 => "المدة (أيام)", 3 => "Duración (días)", _ => "Durée (jours)" },
        "Email" => match lang { 1 => "Email", 2 => "البريد الإلكتروني", 3 => "Correo", _ => "E-mail" },
        "Email (sign-in)" => match lang { 1 => "Email (sign-in)", 2 => "البريد (تسجيل الدخول)", 3 => "Correo (inicio de sesión)", _ => "E-mail (connexion)" },
        "Email required." => match lang { 1 => "Email required.", 2 => "البريد الإلكتروني مطلوب.", 3 => "El correo es obligatorio.", _ => "E-mail requis." },
        "Enable" => match lang { 1 => "Enable", 2 => "تفعيل", 3 => "Activar", _ => "Activer" },
        "End" => match lang { 1 => "End", 2 => "النهاية", 3 => "Fin", _ => "Fin" },
        "Ends" => match lang { 1 => "Ends", 2 => "ينتهي", 3 => "Termina", _ => "Fin" },
        "Enter your gym's Supabase info (URL + service_role key), then your credentials." => match lang { 1 => "Enter your gym's Supabase info (URL + service_role key), then your credentials.", 2 => "أدخل معلومات Supabase لقاعتك (الرابط + مفتاح service_role)، ثم بيانات الدخول.", 3 => "Introduce los datos de Supabase de tu gimnasio (URL + clave service_role) y luego tus credenciales.", _ => "Entrez les informations Supabase de votre salle (URL + clé service_role), puis vos identifiants." },
        "Expense recorded." => match lang { 1 => "Expense recorded.", 2 => "تم تسجيل المصروف.", 3 => "Gasto registrado.", _ => "Dépense enregistrée." },
        "Expenses" => match lang { 1 => "Expenses", 2 => "المصاريف", 3 => "Gastos", _ => "Dépenses" },
        "Expenses appear in the history and are audit-logged." => match lang { 1 => "Expenses appear in the history and are audit-logged.", 2 => "تظهر المصاريف في السجل وتُدوَّن في سجل التدقيق.", 3 => "Los gastos aparecen en el historial y quedan en el registro de auditoría.", _ => "Les dépenses apparaissent dans l'historique et sont journalisées." },
        "Expire today" => match lang { 1 => "Expire today", 2 => "ينتهي اليوم", 3 => "Vence hoy", _ => "Expirent aujourd'hui" },
        "Expired" => match lang { 1 => "Expired", 2 => "منتهٍ", 3 => "Vencido", _ => "Expiré" },
        "Expiring soon (7 days)" => match lang { 1 => "Expiring soon (7 days)", 2 => "ينتهي قريبًا (7 أيام)", 3 => "Por vencer (7 días)", _ => "Expirent bientôt (7 jours)" },
        "File not found. Check the path." => match lang { 1 => "File not found. Check the path.", 2 => "الملف غير موجود. تحقق من المسار.", 3 => "Archivo no encontrado. Comprueba la ruta.", _ => "Fichier introuvable. Verifiez le chemin." },
        "Forgot password?" => match lang { 1 => "Forgot password?", 2 => "نسيت كلمة المرور؟", 3 => "¿Olvidaste tu contraseña?", _ => "Mot de passe oublié ?" },
        "Freeze" => match lang { 1 => "Freeze", 2 => "تجميد", 3 => "Congelar", _ => "Geler" },
        "Fri" => match lang { 1 => "Fri", 2 => "الجمعة", 3 => "Vie", _ => "Ven" },
        "Frozen" => match lang { 1 => "Frozen", 2 => "مجمّد", 3 => "Congelado", _ => "Gelé" },
        "Full copy of the local database (.db) into the GymFlow\\backups folder." => match lang { 1 => "Full copy of the local database (.db) into the GymFlow\\backups folder.", 2 => "نسخة كاملة من قاعدة البيانات المحلية في مجلد النسخ الاحتياطي GymFlow.", 3 => "Copia completa de la base de datos local en la carpeta de copias de GymFlow.", _ => "Copie complète de la base locale (.db) dans le dossier GymFlow\\backups." },
        "Full name" => match lang { 1 => "Full name", 2 => "الاسم الكامل", 3 => "Nombre completo", _ => "Nom complet" },
        "Go to pages" => match lang { 1 => "Go to pages", 2 => "الانتقال إلى الصفحات", 3 => "Ir a las páginas", _ => "Aller aux pages" },
        "Go to…" => match lang { 1 => "Go to…", 2 => "الانتقال إلى…", 3 => "Ir a…", _ => "Aller à…" },
        "Google Maps link" => match lang { 1 => "Google Maps link", 2 => "رابط خرائط Google", 3 => "Enlace de Google Maps", _ => "Lien Google Maps" },
        "Gym closed" => match lang { 1 => "Gym closed", 2 => "القاعة مغلقة", 3 => "Gimnasio cerrado", _ => "Salle fermée" },
        "Gym marked CLOSED — website updated." => match lang { 1 => "Gym marked CLOSED — website updated.", 2 => "تم تعليم القاعة كمغلقة — تم تحديث الموقع.", 3 => "Gimnasio marcado como CERRADO — web actualizada.", _ => "Salle marquée FERMÉE — le site est à jour." },
        "Gym marked OPEN — website updated." => match lang { 1 => "Gym marked OPEN — website updated.", 2 => "تم تعليم القاعة كمفتوحة — تم تحديث الموقع.", 3 => "Gimnasio marcado como ABIERTO — web actualizada.", _ => "Salle marquée OUVERTE — le site est à jour." },
        "Gym name" => match lang { 1 => "Gym name", 2 => "اسم القاعة", 3 => "Nombre del gimnasio", _ => "Nom de la salle" },
        "Gym open" => match lang { 1 => "Gym open", 2 => "القاعة مفتوحة", 3 => "Gimnasio abierto", _ => "Salle ouverte" },
        "Gym profile & hours" => match lang { 1 => "Gym profile & hours", 2 => "ملف القاعة وساعات العمل", 3 => "Perfil del gimnasio y horarios", _ => "Profil de la salle & horaires" },
        "I already have an account (recover my data)" => match lang { 1 => "I already have an account (recover my data)", 2 => "لدي حساب بالفعل (استعادة بياناتي)", 3 => "Ya tengo una cuenta (recuperar mis datos)", _ => "J'ai déjà un compte (récupérer mes données)" },
        "Incorrect PIN." => match lang { 1 => "Incorrect PIN.", 2 => "رمز PIN غير صحيح.", 3 => "PIN incorrecto.", _ => "PIN incorrect." },
        "Incorrect email or password." => match lang { 1 => "Incorrect email or password.", 2 => "البريد أو كلمة المرور غير صحيحة.", 3 => "Correo o contraseña incorrectos.", _ => "E-mail ou mot de passe incorrect." },
        "Incorrect password." => match lang { 1 => "Incorrect password.", 2 => "كلمة المرور غير صحيحة.", 3 => "Contraseña incorrecta.", _ => "Mot de passe incorrect." },
        "Interface language" => match lang { 1 => "Interface language", 2 => "لغة الواجهة", 3 => "Idioma de la interfaz", _ => "Langue de l'interface" },
        "Invalid backup: the file failed the integrity check." => match lang { 1 => "Invalid backup: the file failed the integrity check.", 2 => "نسخة احتياطية غير صالحة: فشل فحص السلامة.", 3 => "Copia no válida: falló la comprobación de integridad.", _ => "Sauvegarde invalide : le fichier ne passe pas le contrôle d'intégrité." },
        "Keyboard shortcuts" => match lang { 1 => "Keyboard shortcuts", 2 => "اختصارات لوحة المفاتيح", 3 => "Atajos de teclado", _ => "Raccourcis clavier" },
        "Last active owner cannot be disabled." => match lang { 1 => "Last active owner cannot be disabled.", 2 => "لا يمكن تعطيل آخر مالك نشط.", 3 => "El último propietario activo no puede desactivarse.", _ => "Dernier propriétaire actif : activation requise." },
        "Link database and sync" => match lang { 1 => "Link database and sync", 2 => "ربط القاعدة والمزامنة", 3 => "Vincular base de datos y sincronizar", _ => "Lier la base et synchroniser" },
        "Load demo data" => match lang { 1 => "Load demo data", 2 => "تحميل البيانات التجريبية", 3 => "Cargar datos de demostración", _ => "Charger les donnees de demonstration" },
        "Local SQLite" => match lang { 1 => "Local SQLite", 2 => "SQLite محلي", 3 => "SQLite local", _ => "SQLite local" },
        "Local backup" => match lang { 1 => "Local backup", 2 => "نسخة محلية", 3 => "Copia local", _ => "Sauvegarde locale" },
        "Lock the session" => match lang { 1 => "Lock the session", 2 => "قفل الجلسة", 3 => "Bloquear la sesión", _ => "Verrouiller la session" },
        "Low stock" => match lang { 1 => "Low stock", 2 => "مخزون منخفض", 3 => "Stock bajo", _ => "Stock faible" },
        "MEMBER" => match lang { 1 => "MEMBER", 2 => "عضو", 3 => "MIEMBRO", _ => "MEMBRE" },
        "Manager" => match lang { 1 => "Manager", 2 => "مدير", 3 => "Gerente", _ => "Manager" },
        "Manager: everything except users, Supabase linking and restore. Staff: check-ins, payments and shop only." => match lang { 1 => "Manager: everything except users, Supabase linking and restore. Staff: check-ins, payments and shop only.", 2 => "المدير: كل شيء عدا المستخدمين وربط Supabase والاستعادة. الموظف: الحضور والمدفوعات والمتجر فقط.", 3 => "Gerente: todo excepto usuarios, vinculación de Supabase y restauración. Personal: entradas, pagos y tienda.", _ => "Manager : tout sauf les utilisateurs, le lien Supabase et la restauration. Employé : présences, paiements et boutique uniquement." },
        "Mark CLOSED (website)" => match lang { 1 => "Mark CLOSED (website)", 2 => "تعليم كمغلق (الموقع)", 3 => "Marcar CERRADO (web)", _ => "Marquer FERMÉ (site)" },
        "Mark OPEN (website)" => match lang { 1 => "Mark OPEN (website)", 2 => "تعليم كمفتوح (الموقع)", 3 => "Marcar ABIERTO (web)", _ => "Marquer OUVERT (site)" },
        "Mark closed" => match lang { 1 => "Mark closed", 2 => "إغلاق", 3 => "Marcar cerrado", _ => "Marquer fermé" },
        "Mark open" => match lang { 1 => "Mark open", 2 => "فتح", 3 => "Marcar abierto", _ => "Marquer ouvert" },
        "Member deleted." => match lang { 1 => "Member deleted.", 2 => "تم حذف العضو.", 3 => "Miembro eliminado.", _ => "Membre supprimé." },
        "Member photo" => match lang { 1 => "Member photo", 2 => "صورة العضو", 3 => "Foto del miembro", _ => "Photo du membre" },
        "Member: " => match lang { 1 => "Member: ", 2 => "العضو: ", 3 => "Miembro: ", _ => "Membre : " },
        "Members" => match lang { 1 => "Members", 2 => "الأعضاء", 3 => "Miembros", _ => "Membres" },
        "Mon" => match lang { 1 => "Mon", 2 => "الاثنين", 3 => "Lun", _ => "Lun" },
        "Name" => match lang { 1 => "Name", 2 => "الاسم", 3 => "Nombre", _ => "Nom" },
        "Name (French)" => match lang { 1 => "Name (French)", 2 => "الاسم (FR)", 3 => "Nombre (FR)", _ => "Nom (français)" },
        "Name required." => match lang { 1 => "Name required.", 2 => "الاسم مطلوب.", 3 => "El nombre es obligatorio.", _ => "Nom requis." },
        "Navigate in the palette" => match lang { 1 => "Navigate in the palette", 2 => "التنقل في لوحة الأوامر", 3 => "Navegar en el panel de comandos", _ => "Naviguer dans la palette" },
        "New announcement" => match lang { 1 => "New announcement", 2 => "إعلان جديد", 3 => "Nuevo anuncio", _ => "Nouvelle annonce" },
        "New class" => match lang { 1 => "New class", 2 => "حصة جديدة", 3 => "Nueva clase", _ => "Nouveau cours" },
        "New coach" => match lang { 1 => "New coach", 2 => "مدرب جديد", 3 => "Nuevo entrenador", _ => "Nouveau coach" },
        "New expense" => match lang { 1 => "New expense", 2 => "مصروف جديد", 3 => "Nuevo gasto", _ => "Nouvelle dépense" },
        "New member" => match lang { 1 => "New member", 2 => "عضو جديد", 3 => "Nuevo miembro", _ => "Nouveau membre" },
        "New plan" => match lang { 1 => "New plan", 2 => "خطة جديدة", 3 => "Nuevo plan", _ => "Nouvelle formule" },
        "New subscription created (renewal)." => match lang { 1 => "New subscription created (renewal).", 2 => "تم إنشاء اشتراك جديد (تجديد).", 3 => "Nueva suscripción creada (renovación).", _ => "Nouvel abonnement créé (renouvellement)." },
        "New user" => match lang { 1 => "New user", 2 => "مستخدم جديد", 3 => "Nuevo usuario", _ => "Nouvel utilisateur" },
        "No" => match lang { 1 => "No", 2 => "لا", 3 => "No", _ => "Non" },
        "No active subscriptions." => match lang { 1 => "No active subscriptions.", 2 => "لا اشتراكات نشطة.", 3 => "Sin suscripciones activas.", _ => "Aucun abonnement actif." },
        "No announcements." => match lang { 1 => "No announcements.", 2 => "لا إعلانات.", 3 => "Sin anuncios.", _ => "Aucune annonce." },
        "No bookings yet. Website requests will appear here after sync." => match lang { 1 => "No bookings yet. Website requests will appear here after sync.", 2 => "لا حجوزات بعد. ستظهر طلبات الموقع هنا بعد المزامنة.", 3 => "Aún no hay reservas. Las solicitudes de la web aparecerán aquí tras sincronizar.", _ => "Aucune réservation pour le moment. Les demandes du site apparaîtront ici après synchronisation." },
        "No check-ins today." => match lang { 1 => "No check-ins today.", 2 => "لا حضور اليوم.", 3 => "Sin entradas hoy.", _ => "Aucune présence aujourd'hui." },
        "No classes scheduled." => match lang { 1 => "No classes scheduled.", 2 => "لا حصص مجدولة.", 3 => "Sin clases programadas.", _ => "Aucun cours planifié." },
        "No coaches yet." => match lang { 1 => "No coaches yet.", 2 => "لا مدربون بعد.", 3 => "Aún no hay entrenadores.", _ => "Aucun coach pour le moment." },
        "No entries yet." => match lang { 1 => "No entries yet.", 2 => "لا إدخالات بعد.", 3 => "Aún no hay registros.", _ => "Aucune entrée pour le moment." },
        "No members yet." => match lang { 1 => "No members yet.", 2 => "لا أعضاء بعد.", 3 => "Aún no hay miembros.", _ => "Aucun membre pour le moment." },
        "No payments yet." => match lang { 1 => "No payments yet.", 2 => "لا مدفوعات بعد.", 3 => "Aún no hay pagos.", _ => "Aucun paiement enregistré." },
        "No plan yet. Create one on the Subscriptions page." => match lang { 1 => "No plan yet. Create one on the Subscriptions page.", 2 => "لا خطة بعد. أنشئ واحدة من صفحة الاشتراكات.", 3 => "Aún no hay planes. Crea uno en la página de Suscripciones.", _ => "Aucune formule. Créez-en une page Abonnements." },
        "No products yet." => match lang { 1 => "No products yet.", 2 => "لا منتجات بعد.", 3 => "Aún no hay productos.", _ => "Aucun produit en boutique." },
        "No recent expenses." => match lang { 1 => "No recent expenses.", 2 => "لا مصاريف حديثة.", 3 => "Sin gastos recientes.", _ => "Aucune dépense récente." },
        "No results." => match lang { 1 => "No results.", 2 => "لا نتائج.", 3 => "Sin resultados.", _ => "Aucun résultat." },
        "No sales recorded." => match lang { 1 => "No sales recorded.", 2 => "لا مبيعات مسجلة.", 3 => "Sin ventas registradas.", _ => "Aucune vente enregistrée." },
        "No sales yet." => match lang { 1 => "No sales yet.", 2 => "لا مبيعات بعد.", 3 => "Aún no hay ventas.", _ => "Aucune vente pour le moment." },
        "No sessions left for this member. Time to renew." => match lang { 1 => "No sessions left for this member. Time to renew.", 2 => "نفدت حصص هذا العضو. حان وقت التجديد.", 3 => "Este miembro no tiene sesiones. Hora de renovar.", _ => "Séances épuisées pour ce membre. Pensez au renouvellement." },
        "No subscription" => match lang { 1 => "No subscription", 2 => "لا اشتراك", 3 => "Sin suscripción", _ => "Aucun abonnement" },
        "No subscriptions expiring soon." => match lang { 1 => "No subscriptions expiring soon.", 2 => "لا اشتراكات تنتهي قريبًا.", 3 => "Sin suscripciones por vencer.", _ => "Aucun abonnement n'expire bientôt." },
        "No subscriptions yet." => match lang { 1 => "No subscriptions yet.", 2 => "لا اشتراكات بعد.", 3 => "Aún no hay suscripciones.", _ => "Aucun abonnement pour le moment." },
        "No users." => match lang { 1 => "No users.", 2 => "لا مستخدمين.", 3 => "Sin usuarios.", _ => "Aucun utilisateur." },
        "None" => match lang { 1 => "None", 2 => "لا شيء", 3 => "Ninguno", _ => "Aucun" },
        "Open" => match lang { 1 => "Open", 2 => "مفتوح", 3 => "Abierto", _ => "Ouvert" },
        "Open / confirm" => match lang { 1 => "Open / confirm", 2 => "فتح / تأكيد", 3 => "Abrir / confirmar", _ => "Ouvrir / valider" },
        "Opens at" => match lang { 1 => "Opens at", 2 => "يُفتح على", 3 => "Abre a las", _ => "Ouverture" },
        "Out of stock." => match lang { 1 => "Out of stock.", 2 => "نفدت الكمية.", 3 => "Sin stock.", _ => "Rupture de stock." },
        "Owner" => match lang { 1 => "Owner", 2 => "مالك", 3 => "Propietario", _ => "Propriétaire" },
        "Owner account created. Welcome!" => match lang { 1 => "Owner account created. Welcome!", 2 => "تم إنشاء حساب المالك. مرحبًا!", 3 => "Cuenta de propietario creada. ¡Bienvenido!", _ => "Compte propriétaire créé. Bienvenue !" },
        "Owner email" => match lang { 1 => "Owner email", 2 => "بريد المالك", 3 => "Correo del propietario", _ => "E-mail du propriétaire" },
        "Owner password" => match lang { 1 => "Owner password", 2 => "كلمة مرور المالك", 3 => "Contraseña del propietario", _ => "Mot de passe (propriétaire)" },
        "PIN too short (4+ digits)." => match lang { 1 => "PIN too short (4+ digits).", 2 => "رمز PIN قصير جدًا (4 أرقام على الأقل).", 3 => "PIN demasiado corto (4+ dígitos).", _ => "PIN trop court (4+ chiffres)." },
        "PIN too short (4+)." => match lang { 1 => "PIN too short (4+).", 2 => "رمز PIN قصير جدًا (4+).", 3 => "PIN demasiado corto (4+).", _ => "PIN trop court (4+)." },
        "Password" => match lang { 1 => "Password", 2 => "كلمة المرور", 3 => "Contraseña", _ => "Mot de passe" },
        "Password too short (4+ characters)." => match lang { 1 => "Password too short (4+ characters).", 2 => "كلمة المرور قصيرة جدًا (4 أحرف على الأقل).", 3 => "Contraseña demasiado corta (4+ caracteres).", _ => "Mot de passe trop court (4+ caractères)." },
        "Password too short (4+)." => match lang { 1 => "Password too short (4+).", 2 => "كلمة المرور قصيرة جدًا (4+).", 3 => "Contraseña demasiado corta (4+).", _ => "Mot de passe trop court (4+)." },
        "Payment history" => match lang { 1 => "Payment history", 2 => "سجل المدفوعات", 3 => "Historial de pagos", _ => "Historique des paiements" },
        "Payment method" => match lang { 1 => "Payment method", 2 => "طريقة الدفع", 3 => "Método de pago", _ => "Moyen de paiement" },
        "Payments" => match lang { 1 => "Payments", 2 => "المدفوعات", 3 => "Pagos", _ => "Paiements" },
        "Permission denied for your role." => match lang { 1 => "Permission denied for your role.", 2 => "غير مسموح لدورك.", 3 => "Permiso denegado para tu rol.", _ => "Permission refusée pour votre rôle." },
        "Phone" => match lang { 1 => "Phone", 2 => "الهاتف", 3 => "Teléfono", _ => "Téléphone" },
        "Photo too large (max 3 MB)." => match lang { 1 => "Photo too large (max 3 MB).", 2 => "الصورة كبيرة جدًا (3MB كحد أقصى).", 3 => "Foto demasiado grande (máx. 3 MB).", _ => "Photo trop volumineuse (max 3 Mo)." },
        "Photo updated." => match lang { 1 => "Photo updated.", 2 => "تم تحديث الصورة.", 3 => "Foto actualizada.", _ => "Photo mise à jour." },
        "Plan" => match lang { 1 => "Plan", 2 => "الخطة", 3 => "Plan", _ => "Formule" },
        "Plan (for a new subscription)" => match lang { 1 => "Plan (for a new subscription)", 2 => "الخطة (لاشتراك جديد)", 3 => "Plan (para una nueva suscripción)", _ => "Formule (pour un nouvel abonnement)" },
        "Plan added." => match lang { 1 => "Plan added.", 2 => "تمت إضافة الخطة.", 3 => "Plan añadido.", _ => "Formule ajoutée." },
        "Price" => match lang { 1 => "Price", 2 => "السعر", 3 => "Precio", _ => "Prix" },
        "Primary color" => match lang { 1 => "Primary color", 2 => "اللون الأساسي", 3 => "Color principal", _ => "Couleur principale" },
        "Print" => match lang { 1 => "Print", 2 => "طباعة", 3 => "Imprimir", _ => "Imprimer" },
        "Print member card" => match lang { 1 => "Print member card", 2 => "طباعة بطاقة العضو", 3 => "Imprimir tarjeta de miembro", _ => "Imprimer la carte membre" },
        "Product added." => match lang { 1 => "Product added.", 2 => "تمت إضافة المنتج.", 3 => "Producto añadido.", _ => "Produit ajouté." },
        "Product not found." => match lang { 1 => "Product not found.", 2 => "المنتج غير موجود.", 3 => "Producto no encontrado.", _ => "Produit introuvable." },
        "Products" => match lang { 1 => "Products", 2 => "المنتجات", 3 => "Productos", _ => "Produits" },
        "Profile & hours" => match lang { 1 => "Profile & hours", 2 => "الملف وساعات العمل", 3 => "Perfil y horarios", _ => "Profil & horaires" },
        "Provide an email/password or a PIN." => match lang { 1 => "Provide an email/password or a PIN.", 2 => "قدّم بريدًا/كلمة مرور أو رمز PIN.", 3 => "Indica un correo/contraseña o un PIN.", _ => "Donnez un e-mail/mot de passe ou un PIN." },
        "Publish" => match lang { 1 => "Publish", 2 => "نشر", 3 => "Publicar", _ => "Publier" },
        "Publish now" => match lang { 1 => "Publish now", 2 => "انشر الآن", 3 => "Publicar ahora", _ => "Publier tout de suite" },
        "Publish now to see it on the website immediately (requires the Supabase link)." => match lang { 1 => "Publish now to see it on the website immediately (requires the Supabase link).", 2 => "انشر الآن ليظهر على الموقع فورًا (يتطلب ربط Supabase).", 3 => "Publica ahora para verlo al instante en la web (requiere Supabase vinculado).", _ => "Publiez maintenant pour la voir immédiatement sur le site (nécessite la liaison Supabase)." },
        "Publish status updated." => match lang { 1 => "Publish status updated.", 2 => "تم تحديث حالة النشر.", 3 => "Estado de publicación actualizado.", _ => "Statut de publication mis à jour." },
        "Published" => match lang { 1 => "Published", 2 => "منشور", 3 => "Publicado", _ => "Publiée" },
        "Quick actions" => match lang { 1 => "Quick actions", 2 => "إجراءات سريعة", 3 => "Acciones rápidas", _ => "Actions rapides" },
        "Quick check-in" => match lang { 1 => "Quick check-in", 2 => "حضور سريع", 3 => "Entrada rápida", _ => "Enregistrement rapide" },
        "Quick themes" => match lang { 1 => "Quick themes", 2 => "سمات سريعة", 3 => "Temas rápidos", _ => "Thèmes rapides" },
        "Reactivate" => match lang { 1 => "Reactivate", 2 => "إعادة تفعيل", 3 => "Reactivar", _ => "Réactiver" },
        "Recent expenses" => match lang { 1 => "Recent expenses", 2 => "المصاريف الأخيرة", 3 => "Gastos recientes", _ => "Dépenses récentes" },
        "Record a payment" => match lang { 1 => "Record a payment", 2 => "تسجيل دفعة", 3 => "Registrar un pago", _ => "Enregistrer un paiement" },
        "Record an expense with the form." => match lang { 1 => "Record an expense with the form.", 2 => "سجّل مصروفًا بواسطة النموذج.", 3 => "Registra un gasto con el formulario.", _ => "Enregistrez une dépense avec le formulaire." },
        "Recover my data" => match lang { 1 => "Recover my data", 2 => "استعادة بياناتي", 3 => "Recuperar mis datos", _ => "Récupérer mes données" },
        "Refresh" => match lang { 1 => "Refresh", 2 => "تحديث", 3 => "Actualizar", _ => "Actualiser" },
        "Remove" => match lang { 1 => "Remove", 2 => "إزالة", 3 => "Quitar", _ => "Retirer" },
        "Renew" => match lang { 1 => "Renew", 2 => "تجديد", 3 => "Renovar", _ => "Renouveler" },
        "Reports" => match lang { 1 => "Reports", 2 => "التقارير", 3 => "Informes", _ => "Rapports" },
        "Restore from a (.db) file" => match lang { 1 => "Restore from a (.db) file", 2 => "الاستعادة من ملف (.db)", 3 => "Restaurar desde un archivo (.db)", _ => "Restaurer depuis un fichier (.db)" },
        "Restore this backup" => match lang { 1 => "Restore this backup", 2 => "استعادة هذه النسخة", 3 => "Restaurar esta copia", _ => "Restaurer cette sauvegarde" },
        "Revenue — last 6 months" => match lang { 1 => "Revenue — last 6 months", 2 => "المداخيل — آخر 6 أشهر", 3 => "Ingresos — últimos 6 meses", _ => "Revenus — 6 derniers mois" },
        "Role" => match lang { 1 => "Role", 2 => "الدور", 3 => "Rol", _ => "Rôle" },
        "SELL" => match lang { 1 => "SELL", 2 => "بيع", 3 => "VENDER", _ => "VENDRE" },
        "Sales" => match lang { 1 => "Sales", 2 => "المبيعات", 3 => "Ventas", _ => "Ventes" },
        "Sales by staff" => match lang { 1 => "Sales by staff", 2 => "مبيعات الموظفين", 3 => "Ventas por personal", _ => "Ventes par employé" },
        "Sales today: " => match lang { 1 => "Sales today: ", 2 => "مبيعات اليوم: ", 3 => "Ventas hoy: ", _ => "Ventes du jour : " },
        "Sat" => match lang { 1 => "Sat", 2 => "السبت", 3 => "Sáb", _ => "Sam" },
        "Save" => match lang { 1 => "Save", 2 => "حفظ", 3 => "Guardar", _ => "Enregistrer" },
        "Save settings" => match lang { 1 => "Save settings", 2 => "حفظ الإعدادات", 3 => "Guardar ajustes", _ => "Enregistrer les paramètres" },
        "Scan a card or type a code to check in a member." => match lang { 1 => "Scan a card or type a code to check in a member.", 2 => "امسح بطاقة أو اكتب رمزًا لتسجيل حضور عضو.", 3 => "Escanea una tarjeta o escribe un código para registrar la entrada.", _ => "Scannez une carte ou saisissez un code pour enregistrer une présence." },
        "Scan the card (barcode reader) or type the member code / phone, then Enter." => match lang { 1 => "Scan the card (barcode reader) or type the member code / phone, then Enter.", 2 => "امسح البطاقة (قارئ رموز شريطية) أو اكتب رمز العضو/الهاتف، ثم Enter.", 3 => "Escanea la tarjeta (lector de códigos) o escribe el código/teléfono del miembro y pulsa Enter.", _ => "Scannez la carte (douchette) ou tapez le code membre / le téléphone, puis Entrée." },
        "Search (name, phone, code)..." => match lang { 1 => "Search (name, phone, code)...", 2 => "بحث (اسم، هاتف، رمز)...", 3 => "Buscar (nombre, teléfono, código)...", _ => "Rechercher (nom, téléphone, code)..." },
        "Search a member…" => match lang { 1 => "Search a member…", 2 => "ابحث عن عضو…", 3 => "Buscar un miembro…", _ => "Rechercher un membre…" },
        "Search a page or an action…" => match lang { 1 => "Search a page or an action…", 2 => "ابحث عن صفحة أو إجراء…", 3 => "Buscar una página o una acción…", _ => "Rechercher une page ou une action…" },
        "Select a member (Members page)." => match lang { 1 => "Select a member (Members page).", 2 => "اختر عضوًا (صفحة الأعضاء).", 3 => "Selecciona un miembro (página Miembros).", _ => "Sélectionnez un membre (page Membres)." },
        "Select a member first." => match lang { 1 => "Select a member first.", 2 => "اختر عضوًا أولًا.", 3 => "Selecciona primero un miembro.", _ => "Sélectionnez d'abord un membre." },
        "Select a member, then create a subscription." => match lang { 1 => "Select a member, then create a subscription.", 2 => "اختر عضوًا، ثم أنشئ اشتراكًا.", 3 => "Selecciona un miembro y luego crea una suscripción.", _ => "Sélectionnez un membre, puis créez un abonnement." },
        "Selected member" => match lang { 1 => "Selected member", 2 => "العضو المختار", 3 => "Miembro seleccionado", _ => "Membre sélectionné" },
        "Session locked" => match lang { 1 => "Session locked", 2 => "الجلسة مقفلة", 3 => "Sesión bloqueada", _ => "Session verrouillée" },
        "Sessions left: " => match lang { 1 => "Sessions left: ", 2 => "الحصص المتبقية: ", 3 => "Sesiones restantes: ", _ => "Séances restantes : " },
        "Settings" => match lang { 1 => "Settings", 2 => "الإعدادات", 3 => "Ajustes", _ => "Paramètres" },
        "Settings saved (local)." => match lang { 1 => "Settings saved (local).", 2 => "تم حفظ الإعدادات (محليًا).", 3 => "Ajustes guardados (local).", _ => "Paramètres enregistrés (local)." },
        "Settings saved and synced." => match lang { 1 => "Settings saved and synced.", 2 => "تم حفظ الإعدادات ومزامنتها.", 3 => "Ajustes guardados y sincronizados.", _ => "Paramètres enregistrés et synchronisés." },
        "Shop" => match lang { 1 => "Shop", 2 => "المتجر", 3 => "Tienda", _ => "Boutique" },
        "Show/hide this help" => match lang { 1 => "Show/hide this help", 2 => "إظهار/إخفاء هذه المساعدة", 3 => "Mostrar/ocultar esta ayuda", _ => "Afficher/masquer cette aide" },
        "Sign in" => match lang { 1 => "Sign in", 2 => "تسجيل الدخول", 3 => "Iniciar sesión", _ => "Se connecter" },
        "Sign in and restore" => match lang { 1 => "Sign in and restore", 2 => "تسجيل الدخول والاستعادة", 3 => "Iniciar sesión y restaurar", _ => "Se connecter et restaurer" },
        "Specialty (FR)" => match lang { 1 => "Specialty (FR)", 2 => "التخصص (FR)", 3 => "Especialidad (FR)", _ => "Spécialité (fr)" },
        "Staff" => match lang { 1 => "Staff", 2 => "موظف", 3 => "Personal", _ => "Employé" },
        "Staff added. They can now sign in with their PIN." => match lang { 1 => "Staff added. They can now sign in with their PIN.", 2 => "تمت إضافة الموظف. يمكنه الآن الدخول برمز PIN.", 3 => "Personal añadido. Ya puede iniciar sesión con su PIN.", _ => "Employé ajouté. Il pourra se connecter par PIN." },
        "Start" => match lang { 1 => "Start", 2 => "البداية", 3 => "Inicio", _ => "Début" },
        "Status" => match lang { 1 => "Status", 2 => "الحالة", 3 => "Estado", _ => "Statut" },
        "Subscription created." => match lang { 1 => "Subscription created.", 2 => "تم إنشاء الاشتراك.", 3 => "Suscripción creada.", _ => "Abonnement créé." },
        "Subscription frozen." => match lang { 1 => "Subscription frozen.", 2 => "تم تجميد الاشتراك.", 3 => "Suscripción congelada.", _ => "Abonnement gelé." },
        "Subscription reactivated (end extended)." => match lang { 1 => "Subscription reactivated (end extended).", 2 => "تمت إعادة تفعيل الاشتراك (تم تمديد النهاية).", 3 => "Suscripción reactivada (fin ampliado).", _ => "Abonnement réactivé (fin prolongée)." },
        "Subscriptions" => match lang { 1 => "Subscriptions", 2 => "الاشتراكات", 3 => "Suscripciones", _ => "Abonnements" },
        "Sun" => match lang { 1 => "Sun", 2 => "الأحد", 3 => "Dom", _ => "Dim" },
        "Supabase account email" => match lang { 1 => "Supabase account email", 2 => "بريد حساب Supabase", 3 => "Correo de la cuenta de Supabase", _ => "E-mail du compte Supabase" },
        "Supabase connection OK." => match lang { 1 => "Supabase connection OK.", 2 => "اتصال Supabase سليم.", 3 => "Conexión con Supabase correcta.", _ => "Connexion Supabase OK." },
        "Supabase is not linked. Open Settings to connect it." => match lang { 1 => "Supabase is not linked. Open Settings to connect it.", 2 => "Supabase غير مربوط. افتح الإعدادات لربطه.", 3 => "Supabase no está vinculado. Abre Ajustes para conectarlo.", _ => "Supabase n'est pas lié. Ouvrez Paramètres pour le connecter." },
        "Supabase linked and synced." => match lang { 1 => "Supabase linked and synced.", 2 => "تم ربط Supabase ومزامنته.", 3 => "Supabase vinculado y sincronizado.", _ => "Supabase lié et synchronisé." },
        "Sync complete." => match lang { 1 => "Sync complete.", 2 => "اكتملت المزامنة.", 3 => "Sincronización completada.", _ => "Synchronisation terminée." },
        "Team" => match lang { 1 => "Team", 2 => "الفريق", 3 => "Equipo", _ => "Équipe" },
        "Test connection" => match lang { 1 => "Test connection", 2 => "اختبار الاتصال", 3 => "Probar conexión", _ => "Tester la connexion" },
        "The database already has data: demo refused." => match lang { 1 => "The database already has data: demo refused.", 2 => "القاعدة تحتوي بيانات بالفعل: رُفضت التجريبية.", 3 => "La base de datos ya tiene datos: demostración rechazada.", _ => "La base contient deja des donnees : demonstration refusee." },
        "This email is already in use." => match lang { 1 => "This email is already in use.", 2 => "هذا البريد مستخدم بالفعل.", 3 => "Este correo ya está en uso.", _ => "Cet e-mail est déjà utilisé." },
        "Thu" => match lang { 1 => "Thu", 2 => "الخميس", 3 => "Jue", _ => "Jeu" },
        "Tip: select a member (Members page), pick the plan, then « Create subscription »." => match lang { 1 => "Tip: select a member (Members page), pick the plan, then « Create subscription ».", 2 => "نصيحة: اختر عضوًا (صفحة الأعضاء)، اختر الخطة، ثم «إنشاء اشتراك».", 3 => "Consejo: selecciona un miembro (página Miembros), elige el plan y luego «Crear suscripción».", _ => "Astuce : sélectionnez un membre (page Membres), choisissez la formule, puis « Créer l'abonnement »." },
        "Tip: select the member on the Members page before charging." => match lang { 1 => "Tip: select the member on the Members page before charging.", 2 => "نصيحة: اختر العضو من صفحة الأعضاء قبل الفوترة.", 3 => "Consejo: selecciona al miembro en la página Miembros antes de cobrar.", _ => "Astuce : sélectionnez le membre dans la page Membres avant d'encaisser." },
        "Title" => match lang { 1 => "Title", 2 => "العنوان", 3 => "Título", _ => "Titre" },
        "Title (FR)" => match lang { 1 => "Title (FR)", 2 => "العنوان (FR)", 3 => "Título (FR)", _ => "Titre (fr)" },
        "Today" => match lang { 1 => "Today", 2 => "اليوم", 3 => "Hoy", _ => "Auj." },
        "Today's check-ins" => match lang { 1 => "Today's check-ins", 2 => "حضور اليوم", 3 => "Entradas de hoy", _ => "Présences du jour" },
        "Today's revenue" => match lang { 1 => "Today's revenue", 2 => "مداخيل اليوم", 3 => "Ingresos de hoy", _ => "Revenu du jour" },
        "Today: " => match lang { 1 => "Today: ", 2 => "اليوم: ", 3 => "Hoy: ", _ => "Aujourd'hui : " },
        "Top plans" => match lang { 1 => "Top plans", 2 => "أفضل الخطط", 3 => "Mejores planes", _ => "Formules populaires" },
        "Top products" => match lang { 1 => "Top products", 2 => "أفضل المنتجات", 3 => "Mejores productos", _ => "Meilleurs produits" },
        "Total" => match lang { 1 => "Total", 2 => "المجموع", 3 => "Total", _ => "Total" },
        "Trial" => match lang { 1 => "Trial", 2 => "تجريبية", 3 => "Prueba", _ => "Essai" },
        "Tue" => match lang { 1 => "Tue", 2 => "الثلاثاء", 3 => "Mar", _ => "Mar" },
        "Unknown code. Check the code or phone number." => match lang { 1 => "Unknown code. Check the code or phone number.", 2 => "رمز غير معروف. تحقق من الرمز أو رقم الهاتف.", 3 => "Código desconocido. Comprueba el código o el teléfono.", _ => "Code inconnu. Vérifiez le code ou le téléphone." },
        "Unlock" => match lang { 1 => "Unlock", 2 => "فتح القفل", 3 => "Desbloquear", _ => "Déverrouiller" },
        "Unpublish" => match lang { 1 => "Unpublish", 2 => "إلغاء النشر", 3 => "Despublicar", _ => "Dépublier" },
        "Users & roles" => match lang { 1 => "Users & roles", 2 => "المستخدمون والأدوار", 3 => "Usuarios y roles", _ => "Utilisateurs & rôles" },
        "Website bookings" => match lang { 1 => "Website bookings", 2 => "حجوزات الموقع", 3 => "Reservas de la web", _ => "Réservations du site" },
        "Wed" => match lang { 1 => "Wed", 2 => "الأربعاء", 3 => "Mié", _ => "Mer" },
        "Welcome back!" => match lang { 1 => "Welcome back!", 2 => "عودة موفقة!", 3 => "¡Bienvenido de nuevo!", _ => "Bon retour !" },
        "Welcome! Set up your gym (only once)." => match lang { 1 => "Welcome! Set up your gym (only once).", 2 => "مرحبًا! أعدّ قاعتك (مرة واحدة فقط).", 3 => "¡Bienvenido! Configura tu gimnasio (solo una vez).", _ => "Bienvenue ! Configurez votre salle (une seule fois)." },
        "Yes" => match lang { 1 => "Yes", 2 => "نعم", 3 => "Sí", _ => "Oui" },
        "Yes, erase everything" => match lang { 1 => "Yes, erase everything", 2 => "نعم، امسح كل شيء", 3 => "Sí, borrar todo", _ => "Oui, tout effacer" },
        "You can reset the app: all local data will be erased and you'll start over (new owner account)." => match lang { 1 => "You can reset the app: all local data will be erased and you'll start over (new owner account).", 2 => "يمكنك إعادة تعيين التطبيق: ستُمحى كل البيانات المحلية وتبدأ من جديد (حساب مالك جديد).", 3 => "Puedes reiniciar la app: se borrarán todos los datos locales y empezarás de cero (nueva cuenta de propietario).", _ => "Vous pouvez réinitialiser l'application : toutes les données locales seront effacées et vous repartirez de zéro (nouveau compte propriétaire)." },
        "You cannot disable your own account." => match lang { 1 => "You cannot disable your own account.", 2 => "لا يمكنك تعطيل حسابك الخاص.", 3 => "No puedes desactivar tu propia cuenta.", _ => "Vous ne pouvez pas désactiver votre propre compte." },
        "anon key (for the website)" => match lang { 1 => "anon key (for the website)", 2 => "مفتاح anon (للموقع)", 3 => "Clave anon (para la web)", _ => "Clé anon (pour le site)" },
        "days" => match lang { 1 => "days", 2 => "يوم", 3 => "días", _ => "jours" },
        "days left" => match lang { 1 => "days left", 2 => "يوم متبقٍ", 3 => "días restantes", _ => "jours restants" },
        "end" => match lang { 1 => "end", 2 => "النهاية", 3 => "fin", _ => "fin" },
        "in stock" => match lang { 1 => "in stock", 2 => "في المخزون", 3 => "en stock", _ => "en stock" },
        "left" => match lang { 1 => "left", 2 => "متبقٍ", 3 => "restantes", _ => "restants" },
        "or staff PIN" => match lang { 1 => "or staff PIN", 2 => "أو رمز PIN للموظف", 3 => "o PIN del personal", _ => "ou PIN employé" },
        "service_role key" => match lang { 1 => "service_role key", 2 => "مفتاح service_role", 3 => "Clave service_role", _ => "Clé service_role" },
        "service_role key (PC only)" => match lang { 1 => "service_role key (PC only)", 2 => "مفتاح service_role (للPC فقط)", 3 => "Clave service_role (solo PC)", _ => "Clé service_role (PC uniquement)" },
        "↑↓ navigate · Enter: open · Esc: close" => match lang { 1 => "↑↓ navigate · Enter: open · Esc: close", 2 => "الأسهم للتنقل · Enter للفتح · Esc للإغلاق", 3 => "↑↓ navegar · Enter: abrir · Esc: cerrar", _ => "↑↓ naviguer · Entrée : ouvrir · Échap : fermer" },
        "Online payment link" => match lang { 1 => "Online payment link", 2 => "رابط الدفع عبر الإنترنت", 3 => "Enlace de pago en línea", _ => "Lien de paiement en ligne" },
        "Branches" => match lang { 1 => "Branches", 2 => "الفروع", 3 => "Sucursales", _ => "Succursales" },
        "Branch name" => match lang { 1 => "Branch name", 2 => "اسم الفرع", 3 => "Nombre de la sucursal", _ => "Nom de la succursale" },
        "City" => match lang { 1 => "City", 2 => "المدينة", 3 => "Ciudad", _ => "Ville" },
        "Add branch" => match lang { 1 => "Add branch", 2 => "إضافة الفرع", 3 => "Añadir sucursal", _ => "Ajouter la succursale" },
        "Use" => match lang { 1 => "Use", 2 => "استخدام", 3 => "Usar", _ => "Utiliser" },
        "Main" => match lang { 1 => "Main", 2 => "الرئيسي", 3 => "Principal", _ => "Principale" },
        "Current branch" => match lang { 1 => "Current branch", 2 => "الفرع الحالي", 3 => "Sucursal actual", _ => "Succursale actuelle" },
        "Revenue by branch" => match lang { 1 => "Revenue by branch", 2 => "المداخيل حسب الفرع", 3 => "Ingresos por sucursal", _ => "Revenus par succursale" },
        "Download & install update" => match lang { 1 => "Download & install update", 2 => "تنزيل التحديث وتثبيته", 3 => "Descargar e instalar actualización", _ => "Télécharger et installer la mise à jour" },
        "Anonymous crash reports" => match lang { 1 => "Anonymous crash reports", 2 => "تقارير أعطال مجهولة الهوية", 3 => "Informes anónimos de fallos", _ => "Rapports d'incident anonymes" },
        _ => return None,
    })
}
