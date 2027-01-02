<p align="center">
  <img src="apps/desktop/ui/logo.png" width="128" alt="GymFlow-Logo">
</p>

<h1 align="center">GymFlow</h1>

<p align="center">
  <strong>Kostenlose &amp; Open-Source-Software für Fitnessstudios — für Studios überall.</strong><br>
  Windows-Desktop-App (100 % offline) · Mitglieder-Website · Optionale Cloud-Sync<br>
  Français · English · العربية · Español · Deutsch
</p>

<p align="center">
  <a href="https://github.com/userkxm00/gym/actions/workflows/ci.yml"><img src="https://img.shields.io/github/actions/workflow/status/userkxm00/gym/ci.yml?branch=main&label=CI" alt="CI-Status"></a>
  <a href="https://github.com/userkxm00/gym/releases"><img src="https://img.shields.io/github/v/release/userkxm00/gym?display_name=tag&sort=semver" alt="Neueste Version"></a>
  <a href="LICENSE"><img src="https://img.shields.io/github/license/userkxm00/gym" alt="Lizenz: MIT"></a>
  <a href="https://github.com/userkxm00/gym/releases"><img src="https://img.shields.io/github/downloads/userkxm00/gym/total" alt="Downloads"></a>
  <img src="https://img.shields.io/badge/Rust-1.75%2B-dea584?logo=rust&logoColor=black" alt="Rust 1.75+">
  <img src="https://img.shields.io/badge/platform-Windows-0EA5E9" alt="Plattform: Windows">
</p>

<p align="center">
  <strong>Deutsch</strong> · <a href="README.md">English</a> · <a href="README.ar.md">العربية</a> · <a href="README.zh-CN.md">简体中文</a> · <a href="README.fr.md">Français</a> · <a href="README.es.md">Español</a>
</p>

<p align="center">
  <img src="assets/readme-hero.png" alt="GymFlow — Studio-Verwaltung, neu gedacht" width="860">
</p>

---

## 📖 Inhaltsverzeichnis

- [Warum GymFlow?](#-warum-gymflow)
- [Funktionen](#-funktionen)
- [Tech-Stack](#-tech-stack)
- [Architektur](#-architektur)
- [Schnellstart](#-schnellstart)
- [Supabase einrichten (optionale Cloud)](#-supabase-einrichten-optionale-cloud)
- [Website-Bereitstellung (Vercel)](#-website-bereitstellung-vercel)
- [Projektstruktur](#-projektstruktur)
- [Internationalisierung](#-internationalisierung)
- [Roadmap](#-roadmap)
- [Mitwirken](#-mitwirken)
- [Sicherheit](#-sicherheit)
- [Lizenz](#-lizenz)

## 💡 Warum GymFlow?

Die meiste Studio-Software ist teuer, geschlossen, monatlich gemietet und
fällt in dem Moment aus, in dem das Internet ausfällt. **GymFlow ist anders:**

- **Kostenlos & Open Source (MIT)** — nutzen, studieren, ändern, ausliefern. Für immer.
- **Offline-first** — die Desktop-App läuft auf einer lokalen SQLite-Datenbank. Kein
  Internet? Kein Problem. Das Studio arbeitet weiter.
- **Deine Daten bleiben deine** — die optionale Synchronisation geht an *dein eigenes*
  Supabase-Projekt mit Schlüsseln, die *du* kontrollierst. Kein Vendor-Lock-in, keine monatliche Miete.
- **Gebaut für die echte Welt** — mehrsprachig (FR/EN/AR/ES/DE), Multi-Filial-Ketten,
  Cash-first-Zahlungen, WhatsApp-Erinnerungen, Barcode-Einlass.
- **Modern & schnell** — native Rust-Desktop-App (kein Electron), flüssige UI,
  Befehlspalette, Tastatur-first, animiertes Dashboard.
- **Eine Website, die deine Mitglieder lieben** — Abos prüfen, Kurse sehen,
  eine Probestunde buchen — in ihrer Sprache, auf ihrem Handy.

## ✨ Funktionen

### 🖥️ Desktop-App (Windows)

| Bereich | Highlights |
|---|---|
| **Mitglieder** | Mitgliedskarten mit Codes, Fotos, WhatsApp-Ablauferinnerungen, Einfrieren/Auftauen, druckbare Mitgliedskarten |
| **Abos & Tarife** | Tarife mit Laufzeit & Punktepaketen, Sitzungs-Durchsetzung beim Einlass, automatische Verlängerungs-Verfolgung |
| **Zahlungen & Quittungen** | Zahlungen erfassen (Bar/Karte/Überweisung/Sonstiges), eindeutige Quittungsnummern, druckbare Quittungen |
| **Einlass** | Karte/Barcode scannen oder Code/Telefon eintippen — sofortige Prüfung, Blockierung bei aufgebrauchten Sitzungen |
| **Shop / Kasse** | Produkte, Lager, Verkäufe mit einem Klick, Niedriglager-Warnungen, Verkaufshistorie |
| **Trainer & Kurse** | Trainerprofile, wöchentlicher Kursplan mit Kapazität |
| **Ankündigungen** | Nach aktivierter Sync auf der Website veröffentlicht |
| **Berichte** | Umsatzdiagramm über 6 Monate, Top-Produkte & Tarife, Verkäufe pro Mitarbeiter, Umsatz pro Filiale |
| **Audit-Log** | Jede sensible Aktion wird aufgezeichnet (wer, was, wann) mit Viewer-Seite |
| **Buchungs-Postfach** | Probe- & Kursbuchungen von der Website landen hier nach der Sync |
| **Exporte** | CSV-Exporte mit einem Klick (Mitglieder, Zahlungen, Verkäufe, Ausgaben) |
| **Sicherheit** | Tägliches Auto-Backup (behält die letzten 7), manuelles Backup/Restore mit Integritätsprüfung, Bildschirmsperre (Strg+L) |
| **Produktivität** | Befehlspalette (Strg+K), Tastaturkürzel (F1), kompakte/komfortable Dichte, Zähl-Statistiken mit Shimmer-Laden |
| **Multi-Filiale** | Ketten: Filialtabelle, Haupt- + aktive Filiale pro PC, Mitglieder/Zahlungen pro Filiale markiert |
| **Rollen** | Inhaber / Manager / Mitarbeiter (Mitarbeiter können sich mit PIN anmelden), berechtigungsgeschützte Aktionen |
| **Updates** | Update-Prüfung beim Start + Download & Installation mit einem Klick aus GitHub Releases |
| **Cloud-Sync (optional)** | Outbox-basiertes Push/Pull mit Supabase, paginiert, offline-tolerant |

### 🌐 Mitglieder-Website (Next.js)

- **Abo-Prüfung** — Mitglieder prüfen verbleibende Tage per Telefon oder Kartencode (datenschutzsichere RPC)
- **Tarife, Trainer, Kursplan, Neuigkeiten** — in der Desktop-App verwaltet, zur Website synchronisiert
- **Live-Kursplätze** — verbleibende Kapazität pro Kurs & Datum
- **Buchungsformular** — kostenlose Probestunde oder Kursreservierung; Anfragen landen im Postfach der Desktop-App
- **Fotogalerie**, Dunkel-/Hellmodus, 8 Farb-Presets + die eigene Primärfarbe des Studios
- **Online-Zahlungsbutton** — sichtbar, wenn das Studio einen Zahlungslink hinterlegt (Stripe Payment Links oder jeder Anbieter)
- **5 Sprachen mit automatischer Erkennung** + echte Sprach-Unterpfade (`/fr`, `/en`, `/ar`, `/es`, `/de`) mit RTL für Arabisch
- **PWA-ready**, vollständiges SEO (Sitemap, robots, OpenGraph, JSON-LD, hreflang)
- **Datenschutz-, AGB- & Support-Seiten** in allen fünf Sprachen
- Läuft kostenlos auf Vercel — siehe [DEPLOY.md](DEPLOY.md)

### ☁️ Cloud-Sync (optional, Supabase)

- Offline-first Outbox-Muster: jede Änderung wird lokal eingereiht und online gepusht
- Paginierter Pull — große Zahlungs-/Anwesenheitshistorien synchronisieren vollständig
- Row-Level-Security: Website (anon-Key) ist schreibgeschützt + nur Buchungen einfügen; der Desktop (`service_role`) ist der einzige Vollschreiber
- Absturzberichte (Opt-in, standardmäßig aus) gehen in eine eigene Tabelle — anonym, ohne Mitgliedsdaten

## 🧰 Tech-Stack

| Ebene | Technologie |
|---|---|
| Desktop-App | **Rust** + **Slint 1.19** (Fluent-Stil, Software-Renderer), SQLite (rusqlite, gebündelt) |
| Sicherheit | Argon2 Passwort-/PIN-Hashing, OS-Keyring für Sync-Zugangsdaten |
| Netzwerk | reqwest (blocking, rustls) — Supabase REST, GitHub Releases |
| Cloud | **Supabase** (PostgreSQL, PostgREST, Auth, Storage) mit RLS |
| Website | **Next.js 14** (App Router) + TypeScript, Liquid-Glass-Design |
| Installer | NSIS (FR/EN/AR/ES), GitHub Actions (test-geprüfte Windows-Releases) |

## 🏗️ Architektur

```mermaid
flowchart LR
    subgraph PC["Studio-PC — Windows"]
        APP["Desktop-App<br/>Rust + Slint"]
        DB[("SQLite<br/>offline-first")]
        OB[("Sync-Outbox")]
        APP --> DB
        APP --> OB
    end
    subgraph CLOUD["Supabase (dein Projekt)"]
        PG[("PostgreSQL<br/>+ RLS-Policies")]
        ST[("Storage<br/>gym-media Bucket")]
    end
    subgraph WEB["Mitglieder-Website — Vercel"]
        SITE["Next.js-Website<br/>5 Sprachen"]
    end
    OB -->|"Push / Pull<br/>(service_role-Key)"| PG
    SITE -->|"anon-Key: nur Lesen<br/>+ Buchungs-Inserts"| PG
    APP -->|"Fotos & Logos"| ST
    SITE -->|"Medien-URLs"| ST
    MEMBERS["Handys der Mitglieder"] --> SITE
```

**So fließt eine Buchung:** Eine Besucherin bucht eine Probestunde auf der
Website → `trial_bookings`-Zeile (anon-Insert) → der nächste Desktop-Sync holt
sie ab → sie erscheint im **Buchungs**-Postfach (mit Badge) → Mitarbeiter
bestätigen mit einem Klick per WhatsApp.

## 🚀 Schnellstart

### Für Studio-Inhaber (ohne Code)

1. **`GymFlow-Setup.exe`** aus dem
   [aktuellen Release](https://github.com/userkxm00/gym/releases/latest) herunterladen und installieren
   (oder die portable `GymFlow.exe` ausführen).
   > Der erste Start kann eine Windows-SmartScreen-Warnung auslösen (unsignierte Builds) —
   > auf *Weitere Informationen* → *Trotzdem ausführen* klicken. Signierte Builds kommen,
   > sobald ein Code-Signing-Zertifikat konfiguriert ist (die CI ist bereit dafür).
2. Einmalig das **Inhaberkonto erstellen** (Studioname, E-Mail, Passwort).
3. Deine Tarife, Trainer, Kurse, Produkte und Mitglieder hinzufügen. Fertig — alles
   funktioniert offline. Optionale Cloud-Sync ist unter **Einstellungen → Supabase**;
   die vollständige Anleitung steht in [DEPLOY.md](DEPLOY.md).

Deine Daten liegen in `%LOCALAPPDATA%\GymFlow\` (`gymflow.db`, tägliche `backups\`,
`photos\`, `exports\`, `crash.log`). Upgrades löschen sie niemals.

### Für Entwickler

Voraussetzungen: **Rust stable** (über [rustup](https://rustup.rs)) und
**Node.js 18+**. Die Desktop-App zielt auf Windows ab, baut aber überall.

```bash
# Desktop-App
cd apps/desktop
cargo run            # Debug-Start
cargo test           # Unit-Tests (CI-Gate — muss bestehen)
cargo build --release

# Website (läuft im Demo-Modus ganz ohne Backend)
cd apps/web
npm install
npm run dev          # http://localhost:3000
npm run build
```

## ☁️ Supabase einrichten (optionale Cloud)

1. Ein Projekt auf [supabase.com](https://supabase.com) erstellen.
2. Im **SQL Editor** den vollständigen Inhalt von
   [`supabase/schema.sql`](supabase/schema.sql) einfügen und auf **Run**
   klicken (Tabellen, RLS-Policies, RPCs, Storage-Bucket, Seed-Einstellungen).
3. Aus **Settings → API** kopieren:
   - **Project URL** → Desktop-Einstellungen + Website-Env
   - **anon-Key** → nur Website (öffentlich sicher, RLS-geschützt)
   - **service_role-Key** → nur Desktop-App — **niemals** auf der Website

Dann in der Desktop-App: **Einstellungen → Supabase** → URL + Keys +
Supabase-Auth-E-Mail/-Passwort eintragen → *Verbindung testen* → *Sync*. Vollständige Anleitung:
[DEPLOY.md](DEPLOY.md).

### Website-Umgebung (Vercel)

| Variable | Wert |
|---|---|
| `NEXT_PUBLIC_SUPABASE_URL` | Deine Projekt-URL |
| `NEXT_PUBLIC_SUPABASE_ANON_KEY` | Der **anon**-Key |
| `NEXT_PUBLIC_SITE_URL` | Deine öffentliche Website-URL (SEO/OG) |

Das Repo auf Vercel mit **Root Directory = `apps/web`** importieren und deployen.
Ohne diese Variablen läuft die Website im Demo-Modus.

## 🗂️ Projektstruktur

```
apps/desktop/          Rust + Slint Windows-App
  src/main.rs          Verdrahtung, Handler, Updates, Absturzberichte
  src/db.rs            SQLite-Wahrheitsquelle (+ Migrationen, Tests)
  src/sync.rs          Supabase-Outbox-Sync (Push/Pull, paginiert)
  src/i18n.rs          Geldformatierung + tr()-Wörterbuch (FR/EN/AR/ES/DE)
  ui/app.slint         die gesamte UI (13 Seiten, Befehlspalette, Sperre…)
  ui/icons/            35 Strich-SVG-Icons
apps/web/              Next.js-Mitglieder-Website
  app/                 Routen inkl. /book, /privacy, /terms, /support
  components/          Header, Home, Plans, Schedule, BookingForm…
  lib/i18n.ts          5-sprachiges Wörterbuch (FR/EN/AR/ES/DE)
  middleware.ts        /fr /en /ar /es /de Sprach-Unterpfade
supabase/schema.sql    der eingefrorene DB-Vertrag (einmal im SQL Editor anwenden)
packaging/             NSIS-Installer (FR/EN/AR/ES) + Icons/Artwork
.github/workflows/     CI (Tests + Web-Build) und test-geprüfte Releases
DEPLOY.md              Schritt-für-Schritt-Deployment-Anleitung
```

## 🌍 Internationalisierung

Die Apps sprechen **Français, English, العربية, Español und Deutsch** — und das
Wörterbuch-Design macht das Hinzufügen einer Sprache zu einer Ein-Datei-Änderung:

- **Desktop:** Jedes Label geht über `root.tr(lang, "English key")`.
  Keys leben in einem match-basierten Wörterbuch (`lookup()` in
  `apps/desktop/src/i18n.rs`) mit einer Spalte pro Sprache. Rust-seitige Nachrichten
  nutzen `pick(lang, fr, en, ar, es, de)`.
- **Website:** Ein typisiertes Wörterbuch in `lib/i18n.ts` — TypeScript verweigert
  den Build, wenn ein Key in irgendeiner Sprache fehlt.
- **Doku:** Diese README gibt es auf Englisch, العربية, 简体中文, Français,
  Español und Deutsch (siehe Umschalter oben).

**Du willst GymFlow in deiner Sprache?** Öffne einen PR mit deiner Spalte — wir
würden sie gerne ausliefern. 🌍

## 🗺️ Roadmap

- [x] Mehrsprachige Apps (FR/EN/AR/ES) + RTL-Website
- [x] Schlüsselbasiertes i18n-Wörterbuch (neue Sprache = eine Spalte)
- [x] In-App-Updates (Download → Installieren → Neustart)
- [x] Multi-Filial-Ketten + Umsatz-pro-Filiale-Berichte
- [x] Optionale anonyme Absturzberichte
- [x] Online-Zahlungslink auf Tarifkarten
- [ ] **Code-Signing-Zertifikat** — die CI ist bereit; braucht ein gekauftes EV-Zertifikat
      (beendet die SmartScreen-Warnung endgültig)
- [x] Desktop-RTL-Spiegelung (Arabisch: Sidebar-Seite, Navigationsreihenfolge, Label-Ausrichtung)
- [x] Fünf UI-Sprachen — FR · EN · AR · ES · DE (weitere Beiträge willkommen!)
- [x] Zahlungslinks pro Tarif — jeder Anbieter (Stripe Payment Links, PayPal, deine Bank…)
- [x] Tiefere PWA-Offline-Unterstützung (gecachte Seiten + Offline-Fallback-Seite)
- [x] Mitglieder-Hub (PWA): Abo, verbleibende Sitzungen, Mitgliedskode, Bezahlen/Verlängern-Button
- [x] **Android-Mitglieder-App (APK)** — native installierbare App: QR-Einlasscode, Programme + Gym-Modus, Übungsbibliothek, Kursplan & Buchung, Offline-Cache (siehe `apps/member`)
- [x] Trainingsprogramme pro Tarif — im Desktop geschrieben, im Mitglieder-Hub gezeigt
- [x] CRM-lite: Buchung → Mitglied mit einem Klick + Rückgewinnungsliste (inaktiv 14+ Tage) mit WhatsApp
- [x] Zugriffskontrolle lite: Einlass-Cooldown (Anti-Passback) in den Einstellungen
- [x] Körperfortschritt-Tracking (Gewichtsprotokoll) — Desktop + Mitglieder-Hub
- [x] Trainingsprotokoll mit persönlichen Rekorden (PR) im Mitglieder-Hub
- [x] Gym-Modus: Programm-Checkliste mit Pausen-Timern im Mitglieder-Hub
- [x] Übungsbibliotheks-Seite (Muskelgruppen + Equipment, 5 Sprachen)
- [x] Hub-Engagement-Stats (Besuche letzte 30 Tage, letzter Besuch)
- [x] Kurskapazität im Desktop — Live-Plätze schon auf dem Web-Kursplan sichtbar

## 🤝 Mitwirken

GymFlow ist MIT-lizenziert und **jeder Entwickler auf der Erde ist willkommen**, es zu
nutzen, zu forken, zu verbessern und Verbesserungen zurückzuschieben. Lies
[CONTRIBUTING.md](CONTRIBUTING.md) zu Setup und Konventionen, und unseren
[Verhaltenskodex](CODE_OF_CONDUCT.md) — sei freundlich, sei hilfsbereit.

Ideen, Fehlerberichte und Feature-Wünsche:
[öffne ein Issue](https://github.com/userkxm00/gym/issues) mit den Templates.

## 🔒 Sicherheit

Eine Schwachstelle gefunden? Bitte befolge [SECURITY.md](SECURITY.md) — nur private
Meldung, niemals ein öffentliches Issue. Studio-Inhaber: Behandle deinen
`service_role`-Key wie ein Master-Passwort.

## 📄 Lizenz

Veröffentlicht unter der **MIT-Lizenz** — siehe [LICENSE](LICENSE).
Frei für privaten und kommerziellen Gebrauch, Änderung und Vertrieb.

## 🙏 Danksagungen

Gebaut mit [Rust](https://www.rust-lang.org),
[Slint](https://slint.dev), [SQLite](https://sqlite.org),
[Supabase](https://supabase.com) und [Next.js](https://nextjs.org).
Danke an jeden Beitragenden und Studio-Inhaber, der daran glaubt, dass Software
frei, offen und offline-freundlich sein sollte.

<p align="center">
  Mit ❤️ gemacht für Studios überall — <strong>gib dem Repo einen Stern ⭐</strong>, wenn GymFlow deinem hilft!
</p>
