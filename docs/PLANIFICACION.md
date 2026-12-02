# Infernales Launcher — Planificación inicial

> Nombre definitivo: **Infernales** (por Los Infernales de Güemes). No usar "Minecraft" en el nombre ni en el logo.
> Estado: borrador v0.1 — pendiente de revisión antes de escribir código.

---

## 1. Visión

Un launcher de Minecraft Java **100 % open source, sin adware y auditable**, que funciona tanto con cuenta Microsoft (premium) como en **modo offline** (sin cuenta), y que cualquiera puede verificar que no contiene virus.

### Principios (en orden de prioridad)

1. **Confianza verificable.** Todo el código es público; los binarios salen de CI público; cada release trae hashes.
2. **Solo fuentes oficiales y públicas.** El juego se baja de Mojang; los mods de APIs públicas (Modrinth). Sin servidores propios que puedan servir contenido.
3. **Simple por defecto.** Elegir versión → Jugar. Lo avanzado existe pero no estorba.
4. **Núcleo desacoplado de la UI.** La lógica vive en una librería reutilizable (y probable CLI); la UI es reemplazable.
5. **Cero telemetría, cero anuncios, cero instaladores de terceros.**

### Qué NO es (alcance negativo)

- No incluye, aloja ni redistribuye el juego, assets ni librerías de Mojang.
- No evade ni falsifica la autenticación de servidores premium (`online-mode=true`).
- No tiene tienda, publicidad, ni sistema de cuentas propio (en v1).

---

## 2. Personas

| Persona | Descripción | Qué necesita |
|---|---|---|
| **Jugador offline** | No tiene cuenta premium; quiere jugar singleplayer, LAN o servidores offline. | Poner un nombre y jugar; confiar en que el programa es seguro. |
| **Jugador premium** | Tiene cuenta Microsoft; busca un launcher liviano y limpio. | Login Microsoft, skins propios, servidores premium. |
| **Jugador de mods** | Quiere Fabric/Forge y mods sin pelear con carpetas. | Instalar mods en un clic, instancias separadas. |
| **Auditor / curioso** | Dev o youtuber que quiere comprobar que es seguro. | Repo claro, builds reproducibles, lista de dominios, hashes. |
| **Contribuidor** | Quiere arreglar un bug o agregar un idioma. | Arquitectura clara, tests, guía de contribución. |

---

## 3. Alcance por versión

| Versión | Contenido |
|---|---|
| **MVP (v0.1)** | Cuenta offline, listar versiones vanilla, descargar + verificar, lanzar, Java automático, UI mínima, Windows. |
| **v0.5** | Instancias múltiples, ajustes (RAM, argumentos JVM, resolución), logs/consola, selector de idioma, asistente de nueva instancia de tres pasos y recomendación básica de RAM según la memoria del equipo. |
| **v1.0** | Login Microsoft, Fabric y Forge/NeoForge sin pasos manuales, mods desde Modrinth con recetas por objetivo y packs `.mrpack`, **Mi PC con configuración automática**, auto-actualización del launcher, Linux y macOS, releases firmadas. |
| **v1.x** | Quilt, importar/exportar instancias, skins offline (Ely.by u otro), temas. |
| **Futuro** | Perfiles compartibles, backups de mundos, gestión de servidores favoritos, plugin API. |

---

## 4. Historias de usuario

Formato: **ID — Como [persona], quiero [acción], para [beneficio].** Prioridad: M = MVP, A = v0.5, B = v1.0, C = posterior.

### Épica E1 — Cuentas

| ID | Historia | Prio | Criterios de aceptación |
|---|---|---|---|
| E1-01 | Como jugador offline, quiero ingresar un nombre de usuario y jugar sin cuenta. | M | Nombre válido (3–16, `[A-Za-z0-9_]`); UUID offline determinístico (`OfflinePlayer:<nombre>`); persiste entre sesiones. |
| E1-02 | Como jugador offline, quiero guardar varios perfiles de nombre y cambiar entre ellos. | A | Lista de cuentas; borrar/renombrar; la última usada queda seleccionada. |
| E1-03 | Como jugador premium, quiero iniciar sesión con mi cuenta Microsoft. | B | Flujo device-code o navegador; tokens guardados cifrados en el keychain del SO; refresco automático; cerrar sesión borra todo. |
| E1-04 | Como jugador, quiero que el launcher me advierta qué no funciona en modo offline (servidores premium, skins). | M | Mensaje claro y no alarmista la primera vez. |

### Épica E2 — Versiones y descarga

| ID | Historia | Prio | Criterios de aceptación |
|---|---|---|---|
| E2-01 | Como jugador, quiero ver las versiones disponibles (release, snapshot, antiguas) y filtrarlas. | M | Lista desde el manifiesto oficial; por defecto solo `release`; caché local con fallback offline. |
| E2-02 | Como jugador, quiero instalar una versión con una barra de progreso real. | M | Descarga de jar, librerías, natives y assets; progreso por bytes y por archivo; cancelable. |
| E2-03 | Como auditor, quiero que cada archivo descargado se verifique por hash. | M | SHA1 del manifiesto verificado; archivo corrupto se re-descarga; falla si el hash no coincide tras reintentos. |
| E2-04 | Como jugador, quiero reanudar una descarga interrumpida sin empezar de cero. | A | Archivos ya válidos se saltan; parciales se reintentan. |
| E2-05 | Como auditor, quiero que el launcher solo contacte dominios de una lista cerrada. | M | Allowlist en código; cualquier otro host se rechaza y se loguea; lista documentada en README. |
| E2-06 | Como jugador, quiero reparar una instalación dañada. | A | Botón "Verificar archivos" re-valida todo el árbol de la versión. |

### Épica E3 — Java

| ID | Historia | Prio | Criterios de aceptación |
|---|---|---|---|
| E3-01 | Como jugador, no quiero instalar Java a mano. | M | Detecta el `javaVersion.component` requerido por la versión; descarga el runtime oficial de Mojang; lo guarda aparte del Java del sistema. |
| E3-02 | Como usuario avanzado, quiero apuntar a mi propio Java. | A | Ruta configurable por instancia; validación de versión mínima. |

### Épica E4 — Lanzamiento

| ID | Historia | Prio | Criterios de aceptación |
|---|---|---|---|
| E4-01 | Como jugador, quiero apretar "Jugar" y que el juego abra. | M | Construye classpath y argumentos según reglas de SO/arquitectura/features; lanza proceso hijo. |
| E4-02 | Como jugador, quiero ver el estado (descargando, iniciando, jugando, cerrado). | M | Estados visibles; detecta cierre y código de salida. |
| E4-03 | Como jugador, quiero ver los logs del juego si algo falla. | A | Consola con stdout/stderr en vivo; botón "copiar log"; archivos de log rotados. |
| E4-04 | Como jugador, quiero configurar RAM y argumentos JVM. | A | Sliders con límites según RAM del equipo; valores por defecto sensatos. |
| E4-05 | Como jugador, quiero que el launcher se minimice o cierre al abrir el juego (a elección). | A | Opción persistente. |

### Épica E5 — Instancias

| ID | Historia | Prio | Criterios de aceptación |
|---|---|---|---|
| E5-01 | Como jugador, quiero tener varias instalaciones aisladas (mundos, mods y ajustes separados). | A | Cada instancia con su carpeta de juego; librerías/assets compartidos para ahorrar disco. |
| E5-02 | Como jugador, quiero duplicar, renombrar, borrar y abrir la carpeta de una instancia. | A | Acciones con confirmación al borrar; no borra mundos sin avisar. |
| E5-03 | Como jugador, quiero importar/exportar una instancia. | C | Formato zip documentado + `.mrpack`. |

### Épica E6 — Mods

| ID | Historia | Prio | Criterios de aceptación |
|---|---|---|---|
| E6-01 | Como jugador de mods, quiero instalar Fabric en una instancia con un clic. | B | Usa la API pública de Fabric Meta; hash verificado. |
| E6-02 | Como jugador de mods, quiero buscar e instalar mods desde Modrinth. | B | Filtra por versión y loader; resuelve dependencias requeridas; hash SHA512 de Modrinth verificado. |
| E6-03 | Como jugador, quiero actualizar o quitar mods desde el launcher. | B | Lista de mods instalados con versión; "actualizar todo". |
| E6-04 | Como jugador, quiero Forge/NeoForge (y después Quilt). | B | Mismo contrato que Fabric mediante `ModLoaderInstaller`; el usuario nunca abre un instalador a mano (ver E9-07). Quilt queda en C. |
| E6-05 | Como jugador, quiero instalar un modpack `.mrpack`. | B | Crea instancia con todos los mods y verifica hashes (ver E9-04). |

### Épica E7 — Confianza y seguridad (transversal)

| ID | Historia | Prio | Criterios de aceptación |
|---|---|---|---|
| E7-01 | Como auditor, quiero verificar que el binario sale del código publicado. | M | Release creada solo por GitHub Actions; hash SHA256 en cada release; instrucciones de verificación. |
| E7-02 | Como usuario, quiero no ver advertencias de "editor desconocido" de Windows. | B | Firma de código (o programa gratuito tipo SignPath OSS / Azure Trusted Signing). |
| E7-03 | Como usuario, quiero que el launcher no envíe ningún dato mío. | M | Sin telemetría; documentado en `SECURITY.md` y verificable en el código. |
| E7-04 | Como auditor, quiero ver las dependencias. | A | `cargo-deny` + `cargo-audit` en CI; SBOM adjunto a cada release. |

### Épica E9 — Mods y cargadores sin vueltas

**Principio:** instalar mods tiene que ser facilísimo, visual e intuitivo. El usuario no elige un "cargador" a ciegas ni abre instaladores: dice qué quiere lograr y Infernales decide e instala todo.

| ID | Historia | Prio | Criterios de aceptación |
|---|---|---|---|
| E9-01 | Como jugador de mods, quiero elegir un objetivo ("que corra más fluido", "shaders", "minimapa") y que el launcher instale los mods necesarios. | B | Recetas curadas en el repo (JSON público, revisables por PR); al elegir una se muestra la lista de mods, se comprueba compatibilidad con la versión y el cargador, y se instala todo con un clic. |
| E9-02 | Como jugador, quiero que el launcher elija Fabric, Forge o NeoForge por mí según lo que quiero instalar. | B | Opción "Elegí por mí" por defecto; si un mod solo existe para otro cargador, se ofrece "Crear instancia con este mod" y se crea con el cargador correcto. Explicación en una frase, sin jerga. |
| E9-03 | Como jugador, quiero ver qué se va a instalar (mods y dependencias) y si es compatible antes de confirmar. | B | Bandeja "Para instalar" con la lista, las dependencias marcadas y un indicador de compatibilidad por mod. Nada se instala sin ese resumen. |
| E9-04 | Como jugador, quiero instalar un pack de mods listo con un clic. | B | Packs `.mrpack` de Modrinth; se crea una instancia nueva con el cargador y los mods correctos; hashes verificados; no toca instancias existentes. |
| E9-05 | Como jugador, quiero un asistente de nueva instancia en tres pasos (qué jugar, versión, nombre). | A | Paso 1: normal, con mods o pack. Paso 2: versión con la recomendada para mi PC marcada y, si hay mods, elección de cargador con "Elegí por mí". Paso 3: nombre y resumen. |
| E9-06 | Como jugador, quiero quitar un mod o un pack sin romper la instancia. | B | Al quitar un mod se avisa de los que dependen de él; la instancia vuelve a la lista anterior. |
| E9-07 | Como jugador, quiero instalar Forge o NeoForge sin hacer nada manual. | B | El launcher ejecuta el instalador oficial de forma interna; nunca se le pide al usuario abrir un `.jar`. |

### Épica E10 — Mi PC y configuración automática

| ID | Historia | Prio | Criterios de aceptación |
|---|---|---|---|
| E10-01 | Como jugador, quiero que el launcher detecte los componentes de mi PC (procesador, placa de video, RAM, disco, pantalla). | B | Solo lectura y local, sin red. Muestra lo detectado y permite corregirlo a mano si está mal. |
| E10-02 | Como jugador, quiero ver el nivel de mi PC (básica, media, alta) y entender por qué. | B | Reglas deterministas y públicas; una línea de explicación por cada decisión. |
| E10-03 | Como jugador, quiero ver una configuración recomendada para Minecraft con el valor actual y el recomendado. | B | Memoria, distancia de render, límite de FPS, partículas, argumentos de Java y mods de rendimiento; cada fila con casilla, valor actual, valor recomendado y motivo. |
| E10-04 | Como jugador, quiero un botón "Configuración automática" que aplique la recomendación. | B | Aplica solo lo tildado, solo a la instancia elegida; los mods se instalan únicamente con confirmación; antes se guarda una copia. |
| E10-05 | Como jugador, quiero deshacer la configuración automática. | B | "Deshacer" restaura la copia exacta de `options.txt` y `instance.json`. |
| E10-06 | Como jugador nuevo, quiero que el asistente de instancia me marque la versión y la memoria recomendadas. | A | Con solo la RAM total del equipo ya se recomienda una memoria razonable (versión mínima, antes del módulo completo). |
| E10-07 | Como auditor, quiero comprobar que esta información no sale de mi PC. | B | El módulo no hace ninguna solicitud de red; así figura en el registro de red y en `SECURITY.md`. |

**Notas técnicas de E10**
- **Detección:** CPU, RAM y disco con la crate `sysinfo`; GPU con DXGI/WMI en Windows, `/sys` y `lspci` en Linux, `system_profiler` en macOS; pantalla con la API del sistema.
- **Motor de reglas:** tabla pública de familias de GPU con una clase de rendimiento (integrada, básica, media, alta), combinada con RAM y núcleos. Cada recomendación guarda su "por qué".
- **Qué aplica:** `options.txt` de la instancia (`renderDistance`, `maxFps`, `particles`, `graphicsMode`, etc.), memoria y argumentos de JVM en `instance.json`, y mods de rendimiento con confirmación.
- **Seguridad:** copia con fecha de `options.txt` e `instance.json` antes de aplicar; nunca toca instancias que el usuario no eligió.
- **Límites:** si la GPU no se reconoce, se usan valores conservadores y el usuario puede corregir el dato. Es una recomendación, no una garantía de FPS.

### Épica E8 — Experiencia y plataforma

| ID | Historia | Prio | Criterios de aceptación |
|---|---|---|---|
| E8-01 | Como usuario hispanohablante, quiero la interfaz en español (y poder cambiar a inglés). | A | i18n con archivos de traducción; detecta idioma del SO. |
| E8-02 | Como usuario, quiero que el launcher se actualice solo de forma segura. | B | Updater con firma verificada; opt-out disponible. |
| E8-03 | Como usuario, quiero tema claro/oscuro. | A | Sigue al SO por defecto. |
| E8-04 | Como usuario de Linux/macOS, quiero el mismo launcher. | B | CI compila las tres plataformas. |
| E8-05 | Como usuario, quiero un modo portable. | C | Carpeta de datos junto al ejecutable. |

---

## 5. Requisitos no funcionales

| Área | Requisito |
|---|---|
| **Seguridad** | Allowlist de dominios; verificación de hash en toda descarga; protección contra path traversal al extraer zips/natives; tokens en keychain del SO; CSP estricta en la webview; sin ejecución de comandos arbitrarios desde la UI. |
| **Rendimiento** | Descargas concurrentes (8–16 en paralelo), HTTP/2, reutilización de conexiones; arranque del launcher < 1 s; instalador < 15 MB. |
| **Robustez** | Reintentos con backoff; escritura atómica de JSON de configuración (archivo temporal + rename); nunca dejar instalaciones a medias marcadas como válidas. |
| **Portabilidad** | Windows 10+, Linux (x64/arm64), macOS (Intel/Apple Silicon) en v1. |
| **Accesibilidad** | Navegación por teclado, contraste AA, tamaños de fuente escalables. |
| **Mantenibilidad** | Núcleo con tests unitarios sin red (fixtures); cobertura mínima en parser de versiones y constructor de argumentos. |
| **Licencia** | GPL-3.0 o MIT (decisión abierta, ver §13). |

---

## 6. Arquitectura

> **Importante:** esta sección es un resumen inicial. La arquitectura vigente (arquitectura limpia en crates por capas) está en [`ARQUITECTURA.md`](ARQUITECTURA.md), los presupuestos de peso y consumo en [`RENDIMIENTO.md`](RENDIMIENTO.md) y las reglas de trabajo en [`../AGENTS.md`](../AGENTS.md). Si hay diferencias, **ganan esos documentos**. En particular, el crate único `launcher-core` de abajo se divide en `launcher-domain`, `launcher-app` y `launcher-infra`.

### 6.1 Stack propuesto

- **Shell de escritorio:** Tauri 2 (Rust + webview del sistema).
- **Núcleo:** crate Rust `launcher-core`, sin dependencia de Tauri ni de la UI.
- **UI:** TypeScript + Svelte (o React); decisión abierta. Estilos con CSS simple / Tailwind.
- **HTTP:** `reqwest` (rustls, sin OpenSSL). **Async:** `tokio`.
- **Serialización:** `serde` / `serde_json`.
- **Hashes:** `sha1`, `sha2`.
- **Zips:** `zip` (con sanitización de rutas).
- **Keychain:** `keyring`.
- **Tests:** `cargo test` + `wiremock` para simular servidores; Vitest/Playwright para la UI.

### 6.2 Capas

```
┌──────────────────────────────────────────────────────┐
│  UI (Svelte/TS)  — pantallas, estado, i18n            │
└───────────────▲──────────────────────────────────────┘
                │ comandos y eventos (IPC de Tauri)
┌───────────────┴──────────────────────────────────────┐
│  app (Tauri)  — adaptador fino: expone el core a UI   │
└───────────────▲──────────────────────────────────────┘
                │ API de Rust
┌───────────────┴──────────────────────────────────────┐
│  launcher-core  — toda la lógica                      │
│  ┌────────────┐ ┌────────────┐ ┌──────────────────┐   │
│  │ versions   │ │ downloader │ │ java_runtime     │   │
│  │ (manifest, │ │ (cola,     │ │ (detectar/bajar) │   │
│  │ herencia)  │ │ hash,      │ └──────────────────┘   │
│  └────────────┘ │ allowlist) │ ┌──────────────────┐   │
│  ┌────────────┐ └────────────┘ │ launch           │   │
│  │ instances  │ ┌────────────┐ │ (classpath, args,│   │
│  └────────────┘ │ auth       │ │ proceso)         │   │
│  ┌────────────┐ │ (offline,  │ └──────────────────┘   │
│  │ mods       │ │ microsoft) │ ┌──────────────────┐   │
│  │ (loaders,  │ └────────────┘ │ storage/settings │   │
│  │ modrinth)  │                └──────────────────┘   │
│  └────────────┘                                        │
└──────────────────────────────────────────────────────┘
```

### 6.3 Módulos del núcleo

| Módulo | Responsabilidad |
|---|---|
| `versions` | Descarga y cachea `version_manifest_v2.json`; parsea el JSON de cada versión; resuelve `inheritsFrom` (necesario para Fabric/Forge); evalúa `rules` (SO, arquitectura, features). |
| `downloader` | Cola de descargas concurrente con progreso, reintentos, reanudación, verificación de hash y **allowlist de dominios**. Es el único punto del programa que hace red de contenido. |
| `java_runtime` | Determina el runtime necesario por versión; descarga el runtime oficial de Mojang; detecta Javas del sistema como alternativa. |
| `assets` | Lee el índice de assets; descarga objetos a `assets/objects/<hh>/<hash>`; soporta el layout legacy (`virtual`/`map_to_resources`) para versiones antiguas. |
| `libraries` / `natives` | Selecciona librerías por reglas; extrae natives con sanitización de rutas; maneja las diferencias entre versiones viejas y nuevas. |
| `launch` | Construye JVM args + game args con sustitución de variables (`${auth_player_name}`, `${classpath}`…), arma el classpath, lanza el proceso y captura salida. |
| `auth` | Trait `AuthProvider`. Implementaciones: `OfflineAuth` (MVP), `MicrosoftAuth` (v1: OAuth → Xbox Live → XSTS → Minecraft services). |
| `instances` | CRUD de instancias; cada una con su `instance.json` y carpeta de juego. |
| `mods` | Traits `ModLoaderInstaller` y `ModSource`. Implementaciones: Fabric, Modrinth (v1); Forge/NeoForge/Quilt/CurseForge (después). |
| `storage` | Rutas, lectura/escritura atómica de JSON, migraciones de esquema (`schema_version`). |
| `recipes` | Recetas de mods por objetivo y packs sugeridos, en JSON dentro del repo (revisables por PR). Resuelve compatibilidad y dependencias contra Modrinth. |
| `hardware` | Lectura local de CPU, GPU, RAM, disco y pantalla, sin red. Expone un `HardwareProfile` corregible a mano. |
| `autotune` | Motor de reglas: `HardwareProfile` + versión + cargador → nivel de PC y lista de cambios recomendados. Aplica con copia previa y permite deshacer. |
| `events` | Canal tipado de eventos de progreso/estado que la UI consume. |

### 6.4 Estructura del repositorio

```
infernales-launcher/
├─ README.md                  # qué es, cómo verificarlo, dominios usados
├─ SECURITY.md                # qué hace y qué no, cómo reportar
├─ LICENSE
├─ CONTRIBUTING.md
├─ docs/
│  ├─ PLANIFICACION.md        # este documento
│  ├─ ARQUITECTURA.md         # (a futuro) decisiones detalladas
│  └─ VERIFICAR-RELEASE.md    # cómo comprobar hashes y origen
├─ crates/
│  ├─ launcher-core/          # lógica (lib)
│  │  ├─ src/{versions,downloader,java_runtime,assets,libraries,launch,auth,instances,mods,storage,events}/
│  │  └─ tests/ + fixtures/   # JSON de versiones reales para tests sin red
│  └─ launcher-cli/           # CLI mínima sobre el core (útil para probar y para CI)
├─ app/
│  ├─ src-tauri/              # adaptador Tauri (comandos, eventos, config)
│  └─ ui/                     # frontend (src, i18n/, components/, stores/)
├─ .github/
│  └─ workflows/
│     ├─ ci.yml               # fmt, clippy, tests, cargo-audit, cargo-deny
│     └─ release.yml          # build por SO, SHA256, SBOM, firma, publicar
└─ deny.toml
```

### 6.5 Directorios de datos del usuario

```
%APPDATA%/Infernales/            (Windows)   ~/.local/share/infernales/ (Linux)
├─ settings.json
├─ accounts.json              # solo metadatos; tokens en el keychain
├─ cache/                     # manifiestos, índices
├─ shared/
│  ├─ libraries/              # compartidas entre instancias
│  ├─ assets/{indexes,objects}/
│  ├─ versions/<id>/{<id>.json,<id>.jar}
│  └─ runtimes/<component>/   # Java descargado
├─ instances/
│  └─ <id>/{instance.json, game/ (saves, mods, config, logs…)}
└─ logs/                      # logs del launcher, rotados
```

### 6.6 Modelo de datos (esquemas básicos)

```jsonc
// instance.json
{
  "schema_version": 1,
  "id": "a3f9…",
  "name": "Survival 1.21",
  "minecraft_version": "1.21.4",
  "loader": { "type": "fabric", "version": "0.16.9" },   // o null
  "java": { "mode": "auto", "path": null },
  "memory_mb": { "min": 512, "max": 4096 },
  "jvm_args": [],
  "resolution": { "width": 854, "height": 480, "fullscreen": false },
  "last_played": "2026-11-30T12:00:00Z"
}

// accounts.json
{
  "schema_version": 1,
  "selected": "uuid…",
  "accounts": [
    { "type": "offline", "username": "Steve", "uuid": "…" },
    { "type": "microsoft", "username": "Alex", "uuid": "…", "keyring_id": "…" }
  ]
}
```

### 6.7 Flujo de lanzamiento

```
Usuario pulsa "Jugar"
 → auth.resolve(cuenta)                       ⇒ nombre, uuid, token ("0" si offline)
 → versions.resolve(id)                       ⇒ JSON fusionado (con herencia)
 → plan = downloader.plan(version)            ⇒ lista de archivos faltantes/corruptos
 → downloader.run(plan)  ──(eventos progreso)──▶ UI
 → java_runtime.ensure(version.javaVersion)
 → natives.extract(version)
 → launch.build(instance, version, cuenta)    ⇒ comando completo
 → process.spawn(...)  ──(stdout/stderr)──▶ UI (consola)
 → al salir: estado "cerrado" + código de salida
```

---

## 7. Escalabilidad

### 7.1 Puntos de extensión (traits)

```rust
trait AuthProvider        { async fn login(..); async fn refresh(..); fn session(..) -> Session; }
trait VersionProvider     { async fn list(..); async fn fetch(id) -> VersionJson; }   // Mojang hoy; otros mañana
trait ModLoaderInstaller  { fn id() -> &str; async fn versions_for(mc) ; async fn install(instance, ver); }
trait ModSource           { async fn search(..); async fn project(..); async fn download(..); } // Modrinth, CurseForge
trait SkinProvider        { .. }   // futuro: Ely.by / Blessing Skin
```

Agregar Forge, CurseForge o un proveedor de skins = implementar un trait y registrarlo, **sin tocar el lanzamiento**.

### 7.2 Dimensiones de crecimiento

| Dimensión | Estrategia |
|---|---|
| **Más versiones de Minecraft** | El JSON de versión es declarativo; el core interpreta reglas. Fixtures de versiones representativas (1.7.10, 1.12.2, 1.16.5, 1.20.x, 1.21.x, snapshots) en los tests. |
| **Más loaders** | `ModLoaderInstaller` + soporte de `inheritsFrom` desde el MVP para no reescribir luego. |
| **Más plataformas** | Core puro Rust; reglas de SO abstraídas en un solo módulo; CI en matriz. |
| **Más usuarios sin infraestructura propia** | Sin backend. Todo es cliente → APIs públicas; el costo operativo del proyecto es cero. |
| **Más contribuidores** | Core separado, tests rápidos sin red, `CONTRIBUTING.md`, traducciones en archivos planos. |
| **Muchas instancias / mods** | `libraries` y `assets` compartidos; descargas deduplicadas por hash; índices en memoria con carga perezosa. |
| **Cambios de formato** | `schema_version` en cada JSON local + migraciones numeradas. |
| **Cambios de Mojang / Microsoft** | Todo contacto con servicios externos detrás de un trait; cambios del lado de Mojang tocan un único módulo. |

### 7.3 Decisiones para no cerrarse puertas

- UI y core se comunican solo por **comandos y eventos tipados** → se puede sustituir la UI o exponer una CLI.
- `launcher-cli` desde temprano: sirve de banco de pruebas y de "prueba de que el core funciona sin UI".
- Nada de estado global oculto: un `LauncherContext` explícito con rutas, cliente HTTP y configuración.
- Todo path que venga de datos remotos (zips, JSON) pasa por una función única de sanitización.

---

## 8. Seguridad y estrategia de confianza

1. **Allowlist de hosts** (única lista, en código y en README):
   - `piston-meta.mojang.com`, `piston-data.mojang.com`, `launchermeta.mojang.com`, `launcher.mojang.com`
   - `libraries.minecraft.net`, `resources.download.minecraft.net`
   - `meta.fabricmc.net`, `maven.fabricmc.net`
   - `api.modrinth.com`, `cdn.modrinth.com`
   - Endpoints de Microsoft/Xbox/Minecraft services (solo con login premium)
   - `api.github.com` / releases del propio proyecto (solo para el updater)
2. **Hashes obligatorios**: SHA1 (Mojang), SHA512 (Modrinth). Sin hash válido, no se usa el archivo.
3. **Extracción segura**: rechazar rutas con `..`, absolutas o symlinks.
4. **Sin shell**: el proceso de Java se lanza con argumentos en array, nunca por `cmd /c` ni concatenando strings.
5. **Webview endurecida**: CSP estricta, sin `eval`, sin cargar contenido remoto en la UI, permisos Tauri mínimos.
6. **Cadena de suministro**: `Cargo.lock` y `package-lock.json` versionados; `cargo-deny` (licencias, avisos) y `cargo-audit` en CI; dependencias fijadas; SBOM por release.
7. **Releases**: solo desde GitHub Actions; artefactos con SHA256; atestación de procedencia (GitHub Artifact Attestations); firma de código cuando sea posible.
8. **Transparencia**: `SECURITY.md` con política de reporte, lista de dominios, qué se guarda en disco y dónde.
9. **Antivirus**: subir cada release a VirusTotal y enlazar el resultado; reportar falsos positivos a los fabricantes.

---

## 9. Aspectos legales (a validar)

- No redistribuir archivos de Mojang. Todo se descarga en el equipo del usuario, desde Mojang.
- Aviso "No afiliado a Mojang AB ni a Microsoft" en README y pantalla "Acerca de".
- Nombre, logo e íconos propios.
- Dejar claro en la documentación que el modo offline **no** da acceso a servidores premium y que se recomienda comprar el juego.
- Respetar los términos de la API de Modrinth (User-Agent identificable, sin scraping masivo) y de Microsoft para el login.
- Revisar el EULA y las directrices de uso de la marca antes de publicar.

---

## 10. Estrategia de pruebas

| Tipo | Qué cubre |
|---|---|
| **Unitarias** | Parser de versiones, evaluación de `rules`, sustitución de variables, UUID offline, sanitización de rutas, validación de nombres. |
| **De integración (sin red)** | Servidor falso con `wiremock` sirviendo fixtures: instalación completa de una versión, reintentos, hash corrupto, corte a mitad de descarga. |
| **Contrato** | Test periódico en CI (nightly) contra el manifiesto real de Mojang para detectar cambios de formato. |
| **Matriz de versiones** | Construir el comando de lanzamiento para versiones representativas y comparar con salidas esperadas. |
| **UI** | Componentes con Vitest; flujo principal con Playwright contra la app. |
| **Manuales** | Lista de verificación por release: instalar, jugar, cerrar, reparar, desinstalar, en cada SO. |

---

## 11. Roadmap por hitos

| Hito | Entregable | Hecho cuando… |
|---|---|---|
| **H0 — Cimientos** | Repo, licencia, README, CI básico, workspace Rust, `launcher-cli --help`. | CI verde en las 3 plataformas. |
| **H1 — Manifiesto y versiones** | Listar versiones, parsear JSON, evaluar reglas, fixtures. | Tests pasan para ≥ 6 versiones representativas. |
| **H2 — Descargador** | Cola concurrente, hashes, allowlist, progreso, reintentos. | Instala 1.21.x completo desde CLI con hashes válidos. |
| **H3 — Java y lanzamiento** | Runtime automático, natives, classpath, args, proceso. | `launcher-cli play --user Steve --version 1.21.x` abre el juego. |
| **H4 — UI MVP** | Pantalla de inicio, selector de versión, usuario, progreso, consola básica. | Un usuario nuevo instala y juega en < 3 clics. **→ release 0.1** |
| **H5 — Instancias y ajustes** | Multi-instancia, RAM/JVM, reparar, i18n ES/EN, temas. | **→ release 0.5** |
| **H6 — Fabric y Modrinth** | Instalador de Fabric, buscador de mods, dependencias, recetas por objetivo y bandeja "Para instalar". | Instala un mod con dependencias y arranca. |
| **H6b — Forge, NeoForge y packs** | Instalador interno de Forge/NeoForge, instancias creadas con el cargador correcto, packs `.mrpack`. | Un pack de Forge y uno de Fabric se instalan con un clic y ambos arrancan. |
| **H6c — Mi PC** | Módulos `hardware` y `autotune`, pantalla Mi PC, configuración automática con copia y "Deshacer". | En equipos básico, medio y alto las recomendaciones son coherentes y se pueden deshacer. |
| **H7 — Cuenta Microsoft** | Login completo, refresco, keychain. | Entra a un servidor premium. |
| **H8 — Endurecimiento y publicación** | Firma, SBOM, attestations, updater, Linux/macOS, VirusTotal. | **→ release 1.0** |

---

## 12. Riesgos

| Riesgo | Impacto | Mitigación |
|---|---|---|
| Falsos positivos de antivirus | Alto (mata la confianza) | Rust nativo sin empaquetadores raros; firma; builds reproducibles; reportar a los AV. |
| Microsoft exige revisión de apps para usar Minecraft services | Medio | Registrar la app pronto; mientras tanto, el modo offline funciona sin eso; plan B: permitir "usar tu propio client ID". |
| Cambios de formato de Mojang | Medio | Tests de contrato nightly; parser tolerante (campos desconocidos ignorados). |
| Reclamo por marca o EULA | Medio | Nombre propio, aviso de no afiliación, no redistribuir nada. |
| Percepción de "launcher pirata" | Medio | Documentación honesta; login Microsoft de primera clase; incentivo explícito a comprar el juego. |
| Alcance que se infla | Medio | Roadmap por hitos; MVP estricto; cada hito entregable por sí solo. |
| Mantenimiento por una sola persona | Medio | Core simple y bien testeado; `CONTRIBUTING.md` desde el día 1. |
| Instaladores de Forge/NeoForge cambian o son frágiles | Medio | Usar el instalador oficial de forma interna; tests con las versiones más usadas; marcar como "en pruebas" lo que no esté cubierto. |
| Detección de hardware imprecisa (GPU desconocida, portátiles híbridas) | Medio | Valores conservadores si no se reconoce; el usuario puede corregir el dato; nada se aplica sin mostrar el cambio y siempre se puede deshacer. |

---

## 13. Decisiones abiertas

| # | Decisión | Opciones | Propuesta |
|---|---|---|---|
| D1 | Nombre definitivo | **Infernales Launcher** (decidido) | Verificar GitHub, dominio e INPI antes de publicar |
| D2 | Licencia | GPL-3.0 / MIT / Apache-2.0 | **GPL-3.0**: impide forks cerrados con adware |
| D3 | Framework de UI | Svelte / React | Svelte (más liviano) |
| D4 | Plataformas del MVP | Solo Windows / las tres | Windows primero; el core ya nace portable |
| D5 | Idiomas de UI | ES + EN | ES + EN desde H5 |
| D6 | Dónde alojar el repo | Cuenta personal (Froaky) / organización | Cuenta personal al inicio; organización si hay contribuidores |
| D7 | Firma de código | Certificado propio / SignPath OSS / Azure Trusted Signing | **Decidida: SignPath Foundation** (Azure no aplica desde Argentina). Ver `docs/decisiones/0008-firma-de-codigo-con-signpath.md` y `docs/FIRMA-DE-CODIGO.md` |
| D8 | Financiación | Donaciones, auspiciantes en la web, beneficios sin límites de funciones | Propuesta: "sin publicidad en el launcher" y donaciones. **Falta confirmar.** |
| D9 | Dirección visual | A, B o C | **Decidida: app C (vitrina) y web C (lana)**, con la paleta de poncho. |

---

## 14. Próximos pasos inmediatos

1. Revisar este documento y resolver D1–D4.
2. **H0:** inicializar el repositorio, workspace de Rust, CI y `launcher-cli`.
3. **H1:** empezar por el parser de versiones con fixtures reales descargadas del manifiesto de Mojang.

### Pendientes registrados

- Reducir la descarga del runtime de Java usando `lzma` cuando una librería pura en Rust pese poco. Hoy se baja la forma `raw` (150 MB contra 45 MB para `jre-legacy` en Windows x64); ver la decisión [0007](decisiones/0007-runtime-java-sin-comprimir.md).

**Mi PC (épica E10), detectados al revisar las reglas después de la 0.6.0** (ordenados por importancia):

- **La memoria recomendada no mira si la instancia tiene mods.** `memory` en `crates/launcher-domain/src/tuning/rules.rs` decide solo con la clase de la PC y la RAM; el cargador de la instancia solo se usa para mostrar u ocultar la fila de mods (`plan.rs`). Una PC "básica" recibe 2 GB aunque la instancia sea Fabric con muchos mods (o Forge, cuando llegue H6b), y con mods 2 GB se queda corto. Idea: un piso de memoria cuando la instancia tiene cargador de mods, que crezca con la cantidad de mods instalados y quede siempre limitado por la RAM de la PC (hoy: la mitad, hasta 8 GB). Las cifras se deciden midiendo un pack real, no a ojo. Criterios de aceptación: prueba de dominio con perfil básico y una instancia con mods (recomienda más que sin mods), el motivo nuevo en `es.json` y `en.json`, y una corrida real que no se quede sin memoria.
- **La clasificación es muy conservadora con las placas de video integradas.** Una PC con Intel Iris Xe, 12 hilos y 32 GB sale "Básica" porque manda la parte más débil, y recibe 8 chunks y 60 FPS. Idea: evaluar una clase intermedia para integradas modernas (Iris Xe, Arc integrada, Radeon de las Ryzen recientes) en `crates/launcher-domain/src/hardware/gpu.rs`, pero solo después de medir en máquinas reales; los umbrales no se tocan a ojo.
- **Falta comprobar con un mundo abierto que el juego respete la distancia de dibujo y el límite de FPS que escribe Mi PC.** Hoy solo se comprobó que lee el `options.txt` (idioma) y que arranca con la memoria y los argumentos aplicados; la distancia de dibujo exige entrar a un mundo y mirar F3 (ver `docs/PRUEBAS-MANUALES.md`).
- **La fila de mods de rendimiento usa la receta `smooth-performance` (Sodium, Lithium...), pensada para Fabric.** Cuando existan Forge y NeoForge, esa fila necesita su receta equivalente por cargador (a verificar en Modrinth qué mods corresponden a cada uno) para no sugerir mods que no sirven.
