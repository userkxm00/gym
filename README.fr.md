<p align="center">
  <img src="apps/desktop/ui/logo.png" width="128" alt="Logo GymFlow">
</p>

<h1 align="center">GymFlow</h1>

<p align="center">
  <strong>Logiciel de gestion de salles de sport gratuit et open source — pour les salles du monde entier.</strong><br>
  Application desktop Windows (100 % hors ligne) · Site membres · Synchronisation cloud optionnelle<br>
  Français · English · العربية · Español
</p>

<p align="center">
  <a href="https://github.com/userkxm00/gym/actions/workflows/ci.yml"><img src="https://img.shields.io/github/actions/workflow/status/userkxm00/gym/ci.yml?branch=main&label=CI" alt="Statut CI"></a>
  <a href="https://github.com/userkxm00/gym/releases"><img src="https://img.shields.io/github/v/release/userkxm00/gym?display_name=tag&sort=semver" alt="Dernière version"></a>
  <a href="LICENSE"><img src="https://img.shields.io/github/license/userkxm00/gym" alt="Licence : MIT"></a>
  <a href="https://github.com/userkxm00/gym/releases"><img src="https://img.shields.io/github/downloads/userkxm00/gym/total" alt="Téléchargements"></a>
  <img src="https://img.shields.io/badge/Rust-1.75%2B-dea584?logo=rust&logoColor=black" alt="Rust 1.75+">
  <img src="https://img.shields.io/badge/platform-Windows-0EA5E9" alt="Plateforme : Windows">
</p>

<p align="center">
  <a href="README.md">English</a> · <a href="README.ar.md">العربية</a> · <a href="README.zh-CN.md">简体中文</a> · <strong>Français</strong> · <a href="README.es.md">Español</a>
</p>

<p align="center">
  <img src="assets/readme-hero.png" alt="GymFlow — la gestion de salle réinventée" width="860">
</p>

---

## 📖 Sommaire

- [Pourquoi GymFlow ?](#-pourquoi-gymflow-)
- [Fonctionnalités](#-fonctionnalités)
- [Stack technique](#-stack-technique)
- [Architecture](#-architecture)
- [Démarrage rapide](#-démarrage-rapide)
- [Configuration Supabase (cloud optionnel)](#-configuration-supabase-cloud-optionnel)
- [Déploiement du site (Vercel)](#-déploiement-du-site-vercel)
- [Structure du projet](#-structure-du-projet)
- [Internationalisation](#-internationalisation)
- [Feuille de route](#-feuille-de-route)
- [Contribuer](#-contribuer)
- [Sécurité](#-sécurité)
- [Licence](#-licence)

## 💡 Pourquoi GymFlow ?

La plupart des logiciels de salle sont chers, fermés, loués mensuellement et
inutilisables dès que l'internet coupe. **GymFlow est différent :**

- **Gratuit et open source (MIT)** — utilisez-le, étudiez-le, modifiez-le, publiez-le. Pour toujours.
- **Hors ligne d'abord** — l'application desktop fonctionne sur une base SQLite locale. Pas d'internet ? Aucun souci, la salle continue de tourner.
- **Vos données vous appartiennent** — la synchronisation optionnelle va vers *votre propre* projet Supabase avec *vos* clés. Pas de verrouillage, pas de loyer mensuel.
- **Conçu pour le réel** — multilingue (FR/EN/AR/ES), chaînes multi-sites, paiements cash d'abord, rappels WhatsApp, pointage par code-barres.
- **Moderne et rapide** — application Rust native (pas d'Electron), interface Fluent, palette de commandes, tableau de bord animé.
- **Un site que vos membres adorent** — vérifier un abonnement, voir les cours, réserver une séance d'essai — dans leur langue, sur leur téléphone.

## ✨ Fonctionnalités

### 🖥️ Application desktop (Windows)

| Domaine | Points forts |
|---|---|
| **Membres** | Cartes membres avec codes, photos, rappels d'expiration WhatsApp, gel/dégel, cartes imprimables |
| **Abonnements & formules** | Formules à durée et packs de séances, contrôle des séances au pointage, suivi des renouvellements |
| **Paiements & reçus** | Enregistrement des paiements (espèces/carte/virement/autre), numéros de reçu uniques, reçus imprimables |
| **Pointage** | Scan carte/code-barres ou saisie du code/téléphone — validation instantanée, blocage des séances épuisées |
| **Boutique / POS** | Produits et stock, ventes en un clic, alertes de stock faible, historique des ventes |
| **Coachs & cours** | Profils coachs, planning hebdomadaire avec capacité |
| **Annonces** | Publiées sur le site dès la synchronisation activée |
| **Rapports** | Graphique de revenus sur 6 mois, meilleurs produits et formules, ventes par employé, revenus par succursale |
| **Journal d'audit** | Chaque action sensible est enregistrée (qui, quoi, quand) avec une page de consultation |
| **Boîte de réservations** | Les demandes du site (essai/cours) arrivent ici après synchronisation |
| **Exports** | Exports CSV en un clic (membres, paiements, ventes, dépenses) |
| **Sécurité** | Sauvegarde quotidienne automatique (7 dernières), sauvegarde/restauration avec contrôle d'intégrité, verrouillage d'écran (Ctrl+L) |
| **Productivité** | Palette de commandes (Ctrl+K), raccourcis clavier (F1), densité compacte/confortable, statistiques animées |
| **Multi-sites** | Chaînes : table des succursales, succursale principale + active par PC, membres et paiements étiquetés par succursale |
| **Rôles** | Propriétaire / Manager / Staff (connexion staff par PIN), actions contrôlées par permissions |
| **Mises à jour** | Vérification au démarrage + téléchargement et installation en un clic depuis GitHub Releases |
| **Sync cloud (optionnelle)** | Push/pull via outbox avec Supabase, paginé, tolérant aux coupures |

### 🌐 Site membres (Next.js)

- **Vérification d'abonnement** — les membres voient les jours restants par téléphone ou code carte (RPC respectueux de la vie privée)
- **Formules, coachs, planning, actualités** — gérés dans l'application desktop, synchronisés vers le web
- **Places restantes en direct** — capacité restante par cours et par date
- **Formulaire de réservation** — séance d'essai gratuite ou réservation de cours ; les demandes arrivent dans l'application desktop
- **Galerie photo**, mode sombre/clair, 8 couleurs prédéfinies + la couleur principale de la salle
- **Bouton de paiement en ligne** — affiché quand la salle configure un lien de paiement (Stripe Payment Links ou autre prestataire)
- **4 langues avec détection automatique** + vrais sous-chemins de langue (`/fr`, `/en`, `/ar`, `/es`) avec RTL pour l'arabe
- **Prêt pour PWA**, SEO complet (sitemap, robots, OpenGraph, JSON-LD, hreflang)
- **Pages Confidentialité, Conditions et Assistance** dans les quatre langues
- Hébergeable gratuitement sur Vercel — voir [DEPLOY.md](DEPLOY.md)

### ☁️ Synchronisation cloud (optionnelle, Supabase)

- Pattern outbox hors ligne d'abord : chaque changement est mis en file localement et poussé dès le retour du réseau
- Extraction paginée — les gros historiques de paiements/présences se synchronisent en entier
- Sécurité par lignes (RLS) : le site (clé anon) est en lecture seule + insertion de réservations ; l'application desktop (`service_role`) est la seule à écrire avec tous les droits
- Rapports d'incident (optionnels, désactivés par défaut) vers une table dédiée — anonymes, sans données membres

## 🧰 Stack technique

| Couche | Technologie |
|---|---|
| Application desktop | **Rust** + **Slint 1.19** (style Fluent, rendu logiciel), SQLite (rusqlite intégré) |
| Sécurité | Hachage Argon2 (mots de passe/PIN), trousseau système pour les identifiants de sync |
| Réseau | reqwest (bloquant, rustls) — Supabase REST, GitHub Releases |
| Cloud | **Supabase** (PostgreSQL, PostgREST, Auth, Storage) avec RLS |
| Site web | **Next.js 14** (App Router) + TypeScript, design Liquid Glass |
| Installeur | NSIS (FR/EN/AR/ES), GitHub Actions (releases Windows bloquées par les tests) |

## 🏗️ Architecture

```mermaid
flowchart LR
    subgraph PC["Gym PC — Windows"]
        APP["Desktop app<br/>Rust + Slint"]
        DB[("SQLite<br/>offline-first")]
        OB[("Sync outbox")]
        APP --> DB
        APP --> OB
    end
    subgraph CLOUD["Supabase (your project)"]
        PG[("PostgreSQL<br/>+ RLS policies")]
        ST[("Storage<br/>gym-media bucket")]
    end
    subgraph WEB["Member website — Vercel"]
        SITE["Next.js site<br/>4 languages"]
    end
    OB -->|"push / pull<br/>(service_role key)"| PG
    SITE -->|"anon key: read-only<br/>+ booking inserts"| PG
    APP -->|"photos & logos"| ST
    SITE -->|"media URLs"| ST
    MEMBERS["Members' phones"] --> SITE
```

**Le parcours d'une réservation :** un visiteur réserve une séance d'essai sur le site → ligne `trial_bookings` (insertion anon) → la prochaine synchronisation du desktop la récupère → elle apparaît dans la boîte **Réservations** (avec badge) → l'équipe confirme en un clic via WhatsApp.

## 🚀 Démarrage rapide

### Pour les propriétaires de salles (sans code)

1. Téléchargez **`GymFlow-Setup.exe`** depuis la
   [dernière release](https://github.com/userkxm00/gym/releases/latest) et installez-le
   (ou lancez le portable `GymFlow.exe`).
   > Au premier lancement, Windows SmartScreen peut avertir (build non signé) —
   > cliquez sur *Informations supplémentaires* → *Exécuter quand même*. Les builds signés arrivent dès qu'un certificat de signature est configuré (la CI est prête).
2. Créez le **compte propriétaire** une seule fois (nom de la salle, e-mail, mot de passe).
3. Ajoutez vos formules, coachs, cours, produits et membres. Terminé — tout fonctionne hors ligne. La synchronisation cloud optionnelle est dans **Paramètres → Supabase** ; le guide complet est dans [DEPLOY.md](DEPLOY.md).

Vos données vivent dans `%LOCALAPPDATA%\GymFlow\` (`gymflow.db`, `backups\` quotidiens, `photos\`, `exports\`, `crash.log`). Les mises à jour ne les suppriment jamais.

### Pour les développeurs

Prérequis : **Rust** stable (via [rustup](https://rustup.rs)) et **Node.js 18+**. L'application desktop cible Windows mais se compile partout.

```bash
# Application desktop
cd apps/desktop
cargo run            # lancement en debug
cargo test           # tests unitaires (gate CI — doivent passer)
cargo build --release

# Site web (mode démo sans backend)
cd apps/web
npm install
npm run dev          # http://localhost:3000
npm run build
```

## ☁️ Configuration Supabase (cloud optionnel)

1. Créez un projet sur [supabase.com](https://supabase.com).
2. Dans le **SQL Editor**, collez tout le contenu de
   [`supabase/schema.sql`](supabase/schema.sql) et cliquez sur **Run**
   (tables, politiques RLS, RPC, bucket de stockage, réglages de départ).
3. Copiez depuis **Settings → API** :
   - **Project URL** → réglages desktop + variables du site
   - **clé anon** → site uniquement (sûre à exposer, protégée par RLS)
   - **clé service_role** → application desktop uniquement — **jamais** sur le site

Puis dans l'application desktop : **Paramètres → Supabase** → saisissez URL + clés + un e-mail/mot de passe Supabase Auth → *Test connection* → *Synchroniser*. Guide complet : [DEPLOY.md](DEPLOY.md).

### Variables d'environnement du site (Vercel)

| Variable | Valeur |
|---|---|
| `NEXT_PUBLIC_SUPABASE_URL` | L'URL de votre projet |
| `NEXT_PUBLIC_SUPABASE_ANON_KEY` | La clé **anon** |
| `NEXT_PUBLIC_SITE_URL` | L'URL publique de votre site (SEO/OG) |

Importez le dépôt sur Vercel avec **Root Directory = `apps/web`** et déployez. Sans ces variables, le site fonctionne en mode démo.

## 🗂️ Structure du projet

```
apps/desktop/          Application Windows Rust + Slint
  src/main.rs          câblage, handlers, mises à jour, rapports d'incident
  src/db.rs            source de vérité SQLite (+ migrations, tests)
  src/sync.rs          synchronisation Supabase via outbox (push/pull paginé)
  src/i18n.rs          formatage monétaire + dictionnaire tr() (FR/EN/AR/ES)
  ui/app.slint         toute l'interface (13 pages, palette, verrouillage…)
  ui/icons/            35 icônes SVG en trait fin
apps/web/              Site membres Next.js
  app/                 routes incl. /book, /privacy, /terms, /support
  components/          Header, Home, Plans, Schedule, BookingForm…
  lib/i18n.ts          dictionnaire 4 langues (FR/EN/AR/ES)
  middleware.ts        sous-chemins de langue /fr /en /ar /es
supabase/schema.sql    le contrat DB figé (à appliquer une fois dans le SQL Editor)
packaging/             installeur NSIS (FR/EN/AR/ES) + icônes et visuels
.github/workflows/     CI (tests + build web) et releases bloquées par les tests
DEPLOY.md              guide de déploiement pas à pas
```

## 🌍 Internationalisation

Les applications parlent **Français, English, العربية, Español** — et le dictionnaire rend l'ajout d'une langue trivial (un seul fichier) :

- **Desktop :** chaque libellé passe par `root.tr(lang, "English key")`. Les clés vivent dans un dictionnaire unique (`lookup()` dans `apps/desktop/src/i18n.rs`) avec une colonne par langue. Les messages Rust utilisent `pick(lang, fr, en, ar, es)`.
- **Site web :** un dictionnaire typé dans `lib/i18n.ts` — TypeScript refuse de compiler si une clé manque dans une langue.
- **Documentation :** ce README existe en anglais, arabe, chinois simplifié, français et espagnol (voir le sélecteur en haut).

**Vous voulez GymFlow dans votre langue ?** Ouvrez une PR ajoutant votre colonne — nous serions ravis de la publier. 🌍

## 🗺️ Feuille de route

- [x] Applications multilingues (FR/EN/AR/ES) + site RTL
- [x] Dictionnaire i18n par clés (nouvelle langue = une colonne)
- [x] Mises à jour dans l'application (télécharger → installer → redémarrer)
- [x] Chaînes multi-sites + rapports de revenus par succursale
- [x] Rapports d'incident anonymes optionnels
- [x] Bouton de paiement en ligne sur les cartes de formules
- [ ] **Certificat de signature de code** — la CI est prête ; nécessite l'achat d'un certificat EV (supprime l'avertissement SmartScreen définitivement)
- [ ] Miroir RTL complet de l'interface desktop (arabe)
- [ ] Plus de langues d'interface (contributions bienvenues !)
- [ ] Liens de paiement par formule et prestataires plus profonds
- [ ] Support PWA hors ligne plus poussé pour les membres

## 🤝 Contribuer

GymFlow est sous licence MIT et **tous les développeurs du monde entier sont les bienvenus** pour l'utiliser, le forker, l'améliorer et pousser des améliorations vers le dépôt. Lisez [CONTRIBUTING.md](CONTRIBUTING.md) pour l'installation et les conventions, et notre [Code de conduite](CODE_OF_CONDUCT.md) — soyez gentils et aidants.

Idées, rapports de bugs et demandes de fonctionnalités :
[ouvrez une issue](https://github.com/userkxm00/gym/issues) avec les modèles.

## 🔒 Sécurité

Vous avez trouvé une vulnérabilité ? Suivez [SECURITY.md](SECURITY.md) — signalement privé uniquement, jamais d'issue publique. Propriétaires de salles : traitez votre clé `service_role` comme un mot de passe maître.

## 📄 Licence

Publié sous **licence MIT** — voir [LICENSE](LICENSE). Gratuit pour un usage personnel et commercial, la modification et la distribution.

## 🙏 Remerciements

Construit avec [Rust](https://www.rust-lang.org),
[Slint](https://slint.dev), [SQLite](https://sqlite.org),
[Supabase](https://supabase.com) et [Next.js](https://nextjs.org).
Merci à chaque contributeur et propriétaire de salle qui croit que les logiciels devraient être libres, ouverts et tolérants au hors-ligne.

<p align="center">
  Fait avec ❤️ pour les salles du monde entier — <strong>mettez ⭐ au dépôt</strong> si GymFlow aide la vôtre !
</p>
