<p align="center">
  <img src="apps/desktop/ui/logo.png" width="128" alt="Logo de GymFlow">
</p>

<h1 align="center">GymFlow</h1>

<p align="center">
  <strong>Software gratuito y de código abierto para gestionar gimnasios — para gimnasios de todo el mundo.</strong><br>
  Aplicación de escritorio para Windows (100 % sin conexión) · Sitio para miembros · Sincronización en la nube opcional<br>
  Français · English · العربية · Español
</p>

<p align="center">
  <a href="https://github.com/userkxm00/gym/actions/workflows/ci.yml"><img src="https://img.shields.io/github/actions/workflow/status/userkxm00/gym/ci.yml?branch=main&label=CI" alt="Estado de CI"></a>
  <a href="https://github.com/userkxm00/gym/releases"><img src="https://img.shields.io/github/v/release/userkxm00/gym?display_name=tag&sort=semver" alt="Última versión"></a>
  <a href="LICENSE"><img src="https://img.shields.io/github/license/userkxm00/gym" alt="Licencia: MIT"></a>
  <a href="https://github.com/userkxm00/gym/releases"><img src="https://img.shields.io/github/downloads/userkxm00/gym/total" alt="Descargas"></a>
  <img src="https://img.shields.io/badge/Rust-1.75%2B-dea584?logo=rust&logoColor=black" alt="Rust 1.75+">
  <img src="https://img.shields.io/badge/platform-Windows-0EA5E9" alt="Plataforma: Windows">
</p>

<p align="center">
  <a href="README.md">English</a> · <a href="README.ar.md">العربية</a> · <a href="README.zh-CN.md">简体中文</a> · <a href="README.fr.md">Français</a> · <strong>Español</strong>
</p>

<p align="center">
  <img src="assets/readme-hero.png" alt="GymFlow — la gestión de gimnasios reinventada" width="860">
</p>

---

## 📖 Índice

- [¿Por qué GymFlow?](#-por-qué-gymflow)
- [Características](#-características)
- [Tecnologías](#-tecnologías)
- [Arquitectura](#-arquitectura)
- [Inicio rápido](#-inicio-rápido)
- [Configuración de Supabase (nube opcional)](#-configuración-de-supabase-nube-opcional)
- [Despliegue del sitio (Vercel)](#-despliegue-del-sitio-vercel)
- [Estructura del proyecto](#-estructura-del-proyecto)
- [Internacionalización](#-internacionalización)
- [Hoja de ruta](#-hoja-de-ruta)
- [Contribuir](#-contribuir)
- [Seguridad](#-seguridad)
- [Licencia](#-licencia)

## 💡 ¿Por qué GymFlow?

La mayoría del software para gimnasios es caro, cerrado, se alquila cada mes
y deja de funcionar en cuanto se cae internet. **GymFlow es diferente:**

- **Gratuito y de código abierto (MIT)** — úsalo, estúdialo, modifícalo, publícalo. Para siempre.
- **Sin conexión primero** — la app de escritorio funciona sobre una base SQLite local. ¿Sin internet? Sin problema, el gimnasio sigue operando.
- **Tus datos son tuyos** — la sincronización opcional va a *tu propio* proyecto de Supabase con *tus* claves. Sin cautiverio, sin alquiler mensual.
- **Hecho para el mundo real** — multilingüe (FR/EN/AR/ES), cadenas multi-sede, pagos en efectivo primero, recordatorios por WhatsApp, check-in con código de barras.
- **Moderno y rápido** — app nativa en Rust (nada de Electron), interfaz Fluent, paleta de comandos, panel animado.
- **Un sitio que tus miembros adoran** — consultar su suscripción, ver las clases, reservar una sesión de prueba — en su idioma, desde su móvil.

## ✨ Características

### 🖥️ Aplicación de escritorio (Windows)

| Área | Destacados |
|---|---|
| **Miembros** | Tarjetas con códigos, fotos, recordatorios de vencimiento por WhatsApp, congelar/reactivar, tarjetas imprimibles |
| **Suscripciones y planes** | Planes por duración y packs de sesiones, control de sesiones al hacer check-in, seguimiento automático de renovaciones |
| **Pagos y recibos** | Registro de pagos (efectivo/tarjeta/transferencia/otro), números de recibo únicos, recibos imprimibles |
| **Check-in** | Escanear tarjeta/código de barras o escribir código/teléfono — validación instantánea, bloqueo al agotar sesiones |
| **Tienda / POS** | Productos y stock, ventas con un clic, alertas de stock bajo, historial de ventas |
| **Entrenadores y clases** | Perfiles de entrenadores, horario semanal con capacidad |
| **Anuncios** | Se publican en el sitio al activar la sincronización |
| **Informes** | Gráfico de ingresos de 6 meses, mejores productos y planes, ventas por empleado, ingresos por sucursal |
| **Registro de auditoría** | Cada acción sensible queda registrada (quién, qué, cuándo) con página de consulta |
| **Bandeja de reservas** | Las reservas del sitio (prueba/clases) llegan aquí tras sincronizar |
| **Exportaciones** | Exportación CSV con un clic (miembros, pagos, ventas, gastos) |
| **Seguridad** | Copia diaria automática (últimas 7), copia/restauración manual con validación de integridad, bloqueo de pantalla (Ctrl+L) |
| **Productividad** | Paleta de comandos (Ctrl+K), atajos de teclado (F1), densidad compacta/cómoda, estadísticas animadas |
| **Multi-sede** | Cadenas: tabla de sucursales, sucursal principal + activa por PC, miembros y pagos etiquetados por sucursal |
| **Roles** | Propietario / Gerente / Personal (el personal entra con PIN), acciones con permisos |
| **Actualizaciones** | Comprobación al iniciar + descarga e instalación con un clic desde GitHub Releases |
| **Sync en la nube (opcional)** | Push/pull con Supabase basado en outbox, paginado, tolerante a cortes |

### 🌐 Sitio para miembros (Next.js)

- **Consulta de suscripción** — los miembros ven los días restantes por teléfono o código de tarjeta (RPC seguro para la privacidad)
- **Planes, entrenadores, horario, noticias** — gestionados en la app de escritorio y sincronizados a la web
- **Plazas libres en vivo** — capacidad restante por clase y fecha
- **Formulario de reserva** — sesión de prueba gratuita o reserva de clase; las solicitudes llegan a la app de escritorio
- **Galería de fotos**, modo claro/oscuro, 8 colores predefinidos + el color principal del gimnasio
- **Botón de pago en línea** — visible cuando el gimnasio configura un enlace de pago (Stripe Payment Links o cualquier proveedor)
- **4 idiomas con detección automática** + subrutas reales de idioma (`/fr`, `/en`, `/ar`, `/es`) con RTL para el árabe
- **Listo para PWA**, SEO completo (sitemap, robots, OpenGraph, JSON-LD, hreflang)
- **Páginas de Privacidad, Términos y Soporte** en los cuatro idiomas
- Desplegable gratis en Vercel — ver [DEPLOY.md](DEPLOY.md)

### ☁️ Sincronización en la nube (opcional, Supabase)

- Patrón outbox sin conexión primero: cada cambio se encola localmente y se empuja al volver la red
- Extracción paginada — los historiales grandes de pagos/asistencias se sincronizan completos
- Seguridad por filas (RLS): el sitio (clave anon) es de solo lectura + inserción de reservas; la app de escritorio (`service_role`) es la única con escritura total
- Informes de fallos (opcionales, desactivados por defecto) a una tabla dedicada — anónimos, sin datos de miembros

## 🧰 Tecnologías

| Capa | Tecnología |
|---|---|
| App de escritorio | **Rust** + **Slint 1.19** (estilo Fluent, render por software), SQLite (rusqlite integrado) |
| Seguridad | Hash Argon2 de contraseñas/PIN, llavero del sistema para credenciales de sync |
| Red | reqwest (bloqueante, rustls) — Supabase REST, GitHub Releases |
| Nube | **Supabase** (PostgreSQL, PostgREST, Auth, Storage) con RLS |
| Sitio web | **Next.js 14** (App Router) + TypeScript, diseño Liquid Glass |
| Instalador | NSIS (FR/EN/AR/ES), GitHub Actions (releases de Windows con puerta de tests) |

## 🏗️ Arquitectura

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

**El flujo de una reserva:** un visitante reserva una prueba en el sitio → fila en `trial_bookings` (inserción anon) → la siguiente sincronización la trae → aparece en la bandeja de **Reservas** (con insignia) → el personal confirma por WhatsApp con un clic.

## 🚀 Inicio rápido

### Para propietarios de gimnasios (sin código)

1. Descarga **`GymFlow-Setup.exe`** desde la
   [última versión](https://github.com/userkxm00/gym/releases/latest) e instálalo
   (o ejecuta el portable `GymFlow.exe`).
   > El primer arranque puede mostrar un aviso de SmartScreen de Windows (builds sin firmar) —
   > haz clic en *Más información* → *Ejecutar de todas formas*. Los builds firmados llegan cuando se configure un certificado de firma (la CI ya está lista).
2. Crea la **cuenta de propietario** una sola vez (nombre del gimnasio, correo, contraseña).
3. Añade tus planes, entrenadores, clases, productos y miembros. Listo — todo funciona sin conexión. La sincronización opcional está en **Ajustes → Supabase**; la guía completa en [DEPLOY.md](DEPLOY.md).

Tus datos viven en `%LOCALAPPDATA%\GymFlow\` (`gymflow.db`, `backups\` diarios, `photos\`, `exports\`, `crash.log`). Las actualizaciones nunca los borran.

### Para desarrolladores

Requisitos: **Rust** estable (vía [rustup](https://rustup.rs)) y **Node.js 18+**. La app apunta a Windows pero compila en cualquier sistema.

```bash
# App de escritorio
cd apps/desktop
cargo run            # ejecución en debug
cargo test           # tests unitarios (puerta de CI — deben pasar)
cargo build --release

# Sitio web (modo demo sin backend)
cd apps/web
npm install
npm run dev          # http://localhost:3000
npm run build
```

## ☁️ Configuración de Supabase (nube opcional)

1. Crea un proyecto en [supabase.com](https://supabase.com).
2. En el **SQL Editor**, pega todo el contenido de
   [`supabase/schema.sql`](supabase/schema.sql) y haz clic en **Run**
   (tablas, políticas RLS, RPC, bucket de almacenamiento, ajustes semilla).
3. Copia desde **Settings → API**:
   - **Project URL** → ajustes del escritorio + variables del sitio
   - **clave anon** → solo el sitio (segura de exponer, protegida por RLS)
   - **clave service_role** → solo la app de escritorio — **nunca** en el sitio

Luego en la app: **Ajustes → Supabase** → introduce URL + claves + un correo/contraseña de Supabase Auth → *Test connection* → *Synchroniser*. Guía completa: [DEPLOY.md](DEPLOY.md).

### Variables de entorno del sitio (Vercel)

| Variable | Valor |
|---|---|
| `NEXT_PUBLIC_SUPABASE_URL` | La URL de tu proyecto |
| `NEXT_PUBLIC_SUPABASE_ANON_KEY` | La clave **anon** |
| `NEXT_PUBLIC_SITE_URL` | La URL pública de tu sitio (SEO/OG) |

Importa el repo en Vercel con **Root Directory = `apps/web`** y despliega. Sin estas variables el sitio funciona en modo demo.

## 🗂️ Estructura del proyecto

```
apps/desktop/          App Windows Rust + Slint
  src/main.rs          cableado, handlers, actualizaciones, informes de fallos
  src/db.rs            fuente de verdad SQLite (+ migraciones, tests)
  src/sync.rs          sync Supabase por outbox (push/pull paginado)
  src/i18n.rs          formato de dinero + diccionario tr() (FR/EN/AR/ES)
  ui/app.slint         toda la interfaz (13 páginas, paleta, bloqueo…)
  ui/icons/            35 iconos SVG de trazo
apps/web/              Sitio Next.js para miembros
  app/                 rutas incl. /book, /privacy, /terms, /support
  components/          Header, Home, Plans, Schedule, BookingForm…
  lib/i18n.ts          diccionario en 4 idiomas (FR/EN/AR/ES)
  middleware.ts        subrutas de idioma /fr /en /ar /es
supabase/schema.sql    el contrato DB congelado (aplicar una vez en el SQL Editor)
packaging/             instalador NSIS (FR/EN/AR/ES) + iconos y arte
.github/workflows/     CI (tests + build web) y releases con puerta de tests
DEPLOY.md              guía de despliegue paso a paso
```

## 🌍 Internacionalización

Las apps hablan **Français, English, العربية, Español** — y el diseño de diccionario hace que añadir un idioma sea cambiar un solo archivo:

- **Escritorio:** cada texto pasa por `root.tr(lang, "English key")`. Las claves viven en un único diccionario (`lookup()` en `apps/desktop/src/i18n.rs`) con una columna por idioma. Los mensajes Rust usan `pick(lang, fr, en, ar, es)`.
- **Sitio web:** un diccionario tipado en `lib/i18n.ts` — TypeScript se niega a compilar si falta una clave en algún idioma.
- **Documentación:** este README existe en inglés, árabe, chino simplificado, francés y español (ver el selector arriba).

**¿Quieres GymFlow en tu idioma?** Abre un PR añadiendo tu columna — ¡nos encantaría publicarlo! 🌍

## 🗺️ Hoja de ruta

- [x] Apps multilingües (FR/EN/AR/ES) + sitio RTL
- [x] Diccionario i18n por claves (nuevo idioma = una columna)
- [x] Actualizaciones dentro de la app (descargar → instalar → reiniciar)
- [x] Cadenas multi-sede + informes de ingresos por sucursal
- [x] Informes anónimos de fallos opcionales
- [x] Botón de pago en línea en las tarjetas de planes
- [ ] **Certificado de firma de código** — la CI está lista; necesita un certificado EV comprado (elimina el aviso de SmartScreen para siempre)
- [ ] Reflejo RTL completo del layout de escritorio (árabe)
- [ ] Más idiomas de interfaz (¡contribuciones bienvenidas!)
- [ ] Enlaces de pago por plan y proveedores más profundos
- [ ] Soporte PWA sin conexión más profundo para miembros

## 🤝 Contribuir

GymFlow está bajo MIT y **todos los desarrolladores del mundo son bienvenidos** a usarlo, bifurcarlo, mejorarlo y enviar mejoras al repo. Lee [CONTRIBUTING.md](CONTRIBUTING.md) para la configuración y las convenciones, y nuestro [Código de conducta](CODE_OF_CONDUCT.md) — sé amable y servicial.

Ideas, informes de errores y peticiones:
[abre un issue](https://github.com/userkxm00/gym/issues) con las plantillas.

## 🔒 Seguridad

¿Encontraste una vulnerabilidad? Sigue [SECURITY.md](SECURITY.md) — solo informes privados, nunca un issue público. Propietarios: tratad vuestra clave `service_role` como una contraseña maestra.

## 📄 Licencia

Publicado bajo la **licencia MIT** — ver [LICENSE](LICENSE). Gratis para uso personal y comercial, modificación y distribución.

## 🙏 Agradecimientos

Hecho con [Rust](https://www.rust-lang.org),
[Slint](https://slint.dev), [SQLite](https://sqlite.org),
[Supabase](https://supabase.com) y [Next.js](https://nextjs.org).
Gracias a cada colaborador y propietario que cree que el software debe ser libre, abierto y amable con el modo sin conexión.

<p align="center">
  Hecho con ❤️ para gimnasios de todo el mundo — <strong>dale ⭐ a la estrella del repo</strong> si GymFlow ayuda al tuyo!
</p>
