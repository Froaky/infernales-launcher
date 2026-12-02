# Arquitectura

Infernales sigue **arquitectura limpia** (también llamada hexagonal o de puertos y adaptadores). Este documento **reemplaza el resumen** de la sección 6 de `PLANIFICACION.md`.

La idea en una frase: **las reglas del negocio no saben nada de la red, del disco ni de la pantalla.** Eso las hace fáciles de probar, de reutilizar y de mantener livianas.

## 1. La regla de dependencia

Las flechas significan "depende de". **Nunca** apuntan hacia afuera.

```
        launcher-cli          app/src-tauri            (raíces de composición)
              │                     │
              └──────────┬──────────┘
                         ▼
                  launcher-infra        (adaptadores: red, disco, SO)
                         │
                         ▼
                   launcher-app         (casos de uso y puertos)
                         │
                         ▼
                  launcher-domain       (reglas puras)
```

Las falsificaciones de los puertos (por ejemplo `InMemoryVersionCatalog`) viven en `launcher-app`, en el módulo `testing`, que solo se compila para pruebas o con la *feature* `testing`. Los demás crates la activan como `dev-dependency`. No hay un crate `testkit` aparte: crearía una dependencia circular con las pruebas del propio `app`.

La interfaz `app/ui` (Svelte) habla con Tauri únicamente a través de `lib/api`.

## 2. Qué hay en cada crate

| Crate | Capa | Contiene | Puede depender de | No puede depender de |
|---|---|---|---|---|
| `launcher-domain` | Reglas | `version`, `instance`, `loader` (cargadores de mods y su elección), `account` (`PlayerName`), `mods` (proyectos, versiones, dependencias, plan de instalación, quitar y recetas; sección 17), `hardware` (`HardwareProfile` y la tabla pública de familias de GPU), `tuning` (`PcTier`, reglas puras: perfil → recomendaciones; sección 18), errores de dominio. | `std`, `serde`, `thiserror` | `tokio`, `reqwest`, `std::fs`, `std::process`, hora actual, cualquier otro crate del repo |
| `launcher-app` | Casos de uso | `usecases/` (instalar versión, lanzar, crear instancia, elegir cargador, buscar, instalar, actualizar y quitar mods, escanear PC, aplicar y deshacer configuración), `ports/` (traits), `events` (progreso), `testing/` (falsificaciones de los puertos; solo para pruebas). | `launcher-domain` | `reqwest`, `sysinfo`, `tauri`, `std::fs` directo |
| `launcher-infra` | Adaptadores | `http` (descargas), `fs`, `mojang`, `loaders` (`fabric`, después `forge`), `modrinth`, `mods_store`, `mod_files`, `mod_icons`, `recipes`, `auth_microsoft`, `hardware_probe` (`hardware_store`, `game_options`, `tuning_backups`), `process`, `keychain`. | `launcher-app`, `launcher-domain`, crates de infraestructura | `tauri`, `launcher-cli` |
| `launcher-cli` | Entrega | Comandos de terminal y composición. Sirve de banco de pruebas del núcleo. | Todos | — |
| `app/src-tauri` | Entrega | Comandos de Tauri **delgados**, DTOs, eventos hacia la UI y composición. | Todos | Lógica de negocio |
| `app/ui` | Interfaz | Pantallas, estado de la vista, i18n. | Solo `lib/api` para hablar con el núcleo | Rutas del disco, red directa |

Una verificación en CI (`scripts/check-layers`) falla si `domain` o `app` incorporan un crate prohibido.

## 3. Puertos y adaptadores: un ejemplo completo

**Puerto** (en `launcher-app`): describe lo que el caso de uso necesita, sin decir cómo.

```rust
//! Port for fetching files safely.

/// Downloads a file and verifies its integrity.
pub trait Downloader {
    /// Downloads `request` to its destination and checks its hash.
    ///
    /// # Errors
    /// [`DownloadError::HashMismatch`] if the content does not match the expected hash.
    async fn fetch(
        &self,
        request: &DownloadRequest,
        progress: &impl ProgressSink,
    ) -> Result<(), DownloadError>;
}
```

**Caso de uso** (en `launcher-app`): depende del puerto, no de una implementación.

```rust
pub struct InstallVersion<D, V> {
    downloader: D,
    versions: V,
}

impl<D: Downloader, V: VersionRepository> InstallVersion<D, V> {
    pub fn new(downloader: D, versions: V) -> Self { Self { downloader, versions } }

    /// Installs every file of a version.
    pub async fn execute(
        &self,
        id: &VersionId,
        progress: &impl ProgressSink,
    ) -> Result<InstalledVersion, InstallError> {
        let plan = self.versions.plan(id).await?;      // what is missing
        for file in plan.missing_files() {
            self.downloader.fetch(&file.into(), progress).await?;
        }
        Ok(plan.into_installed())
    }
}
```

**Adaptador** (en `launcher-infra`): la implementación real.

```rust
pub struct HttpDownloader { client: reqwest::Client, allowed: AllowedHosts }

impl Downloader for HttpDownloader {
    async fn fetch(&self, request: &DownloadRequest, progress: &impl ProgressSink)
        -> Result<(), DownloadError>
    {
        self.allowed.ensure(&request.url)?;   // closed list of domains
        // stream the body, hash incrementally, write to a temp file, then atomic rename
    }
}
```

**Composición** (en `launcher-cli` y `src-tauri`, el único lugar que conoce las implementaciones):

```rust
let downloader = HttpDownloader::new(client, AllowedHosts::official());
let install = InstallVersion::new(downloader, MojangVersions::new(cache));
```

**Prueba** (sin red ni disco):

```rust
let install = InstallVersion::new(FakeDownloader::succeeding(), InMemoryVersions::with(fixture_1_21()));
```

> **Por qué genéricos y no `dyn`:** el despacho estático evita asignaciones, quita la dependencia de `async-trait` y deja el binario más chico. Se usa `dyn` solo donde la implementación se elige en tiempo de ejecución (por ejemplo, el registro de cargadores de mods).

## 4. Errores

- **Un tipo de error por capa**, con `thiserror`. Los adaptadores convierten sus errores técnicos (HTTP, E/S) en errores del puerto en el límite del adaptador.
- `domain` define errores de valores inválidos; `app` define errores de casos de uso (`InstallError`, `LaunchError`).
- `src-tauri` convierte cada error en un `UiError { code, params }`. El `code` es una **clave de traducción** (`download.hash_mismatch`) y la UI la traduce. Nunca viaja texto de error en español dentro del núcleo.

## 5. Progreso, eventos y cancelación

- Los casos de uso reportan avance por el puerto `ProgressSink`. Tauri lo implementa emitiendo eventos a la UI; la CLI lo implementa imprimiendo; las pruebas lo implementan acumulando.
- Toda operación larga recibe un **token de cancelación** y lo respeta en cada iteración.
- Los eventos son pocos y agrupados (máximo unos 10 por segundo) para no recargar la interfaz.

Implementación (H2): `ProgressSink` y `ProgressEvent` en `app/ports`; `ThrottledProgress` (`app/progress.rs`) deja pasar un evento cada 100 ms y siempre el último, midiendo el tiempo con el puerto `Clock`. El token es `CancellationToken` (`app/cancellation.rs`), una bandera compartida sin dependencias.

## 6. Interfaz (`app/ui`)

```
app/ui/src/
├─ lib/
│  ├─ api/            # ÚNICO lugar que llama a Tauri. Usa los tipos generados.
│  │  └─ generated/   # tipos creados desde Rust con ts-rs. No se editan a mano.
│  ├─ i18n/           # es.json, en.json
│  ├─ stores/         # estado compartido mínimo
│  └─ ui/             # componentes de presentación reutilizables (sin lógica)
├─ features/          # una carpeta por pantalla
│  ├─ library/  mods/  servers/  my-pc/  settings/  new-instance/  account/
│  ├─ play/  game-console/  delete-instance/  instance-settings/  instance-actions/
│  │   ├─ README.md       # qué es, qué NO es
│  │   ├─ components/
│  │   ├─ <feature>.store.ts
│  │   └─ <feature>.test.ts
├─ styles/            # tokens.css, global.css
└─ main.ts
```

Reglas de la interfaz:

- Los componentes **presentan**; el estado y las reglas viven en los `store` de la feature o en el núcleo.
- Un componente no supera unas 150 líneas. Si crece, se divide.
- Estilos con las variables de `tokens.css`. Sin colores sueltos en los componentes.
- Cero textos fijos: todo pasa por `i18n`.
- TypeScript en modo estricto, sin `any`.

**La pestaña Mods (H6, pantallas).** Vive en `features/mods/` y se carga a pedido la primera vez que se abre (un fragmento aparte, como Ajustes); sus stores sí están en el paquete inicial porque la biblioteca necesita la cantidad de mods de cada instancia. Son cuatro y cada uno hace una cosa: `ModsStore` (instancia y entrada abierta, las apunta a todas a la misma), `InstallTrayStore` (la bandeja «Para instalar»: planear → mostrar → confirmar → progreso → resumen; **solo `confirm()` instala y solo desde un plan que se mostró**, y manda solo ids), `ModSearchStore` y `InstalledModsStore` (también el flujo de quitar). El estado compartido de «qué sección está abierta» está en `lib/stores/navigation.svelte.ts`. Las reglas puras (cuentas del plan, qué se pidió, quién necesita a quién) están en archivos `.ts` sin estado, con pruebas.

**La pestaña Mi PC (E10, [0022](decisiones/0022-lectura-del-hardware.md)).** Vive en `features/my-pc/` y se carga a pedido como Mods y Ajustes; sus dos stores (`HardwareStore`, `TuningStore`) están en `composition.ts` pero **no piden nada** hasta que la pantalla se abre: la lectura del hardware y la recomendación son perezosas y no hay sondeo. `HardwareStore` lee y corrige (siempre reenvía las correcciones que ya había, porque `correct_hardware` reemplaza todas); `TuningStore` elige la instancia, pide `recommend_tuning`, lleva las filas tildadas, aplica (`apply_tuning` recibe solo los **nombres** tildados) y deshace con confirmación. **La interfaz nunca instala mods**: si `apply_tuning` devuelve `mod_recipe`, un botón abre Mods en esa instancia y deja el plan en la bandeja «Para instalar», que sigue pidiendo confirmación. Las reglas puras (qué nace tildado, qué se manda, cómo se lee un valor, texto ↔ corrección) están en `.ts` sin estado, con pruebas. El simulador del navegador implementa los cinco comandos (`lib/api/mock/mock-tuning*.ts`) con los mismos códigos de error.

**La pantalla «Nueva instancia» (decisión [0020](decisiones/0020-primer-uso-en-dos-clics.md)).** Es una sola pantalla: qué jugar (normal / con mods / pack, «Pronto»), versión (la primera estable ya elegida; «Cambiar» abre la lista virtualizada), nombre, nombre de jugador (solo mientras no hay cuenta, se guarda antes de crear) y, en «Avanzado», memoria y cargador. «Crear y jugar» crea y empieza a jugar; con mods el botón es «Crear y elegir mods» y abre la pestaña Mods en «¿Qué querés lograr?». Los cargadores que soporta cada versión salen de `list_loaders`, que se llama solo cuando la persona quiere mods; «Elegí por mí» manda `loader: "auto"` y el núcleo decide.

## 7. Estructura final del repositorio

```
infernales-launcher/
├─ AGENTS.md  CLAUDE.md  CONTRIBUTING.md  CHANGELOG.md  SECURITY.md  README.md  LICENSE
├─ justfile  lefthook.yml  deny.toml  rustfmt.toml  clippy.toml  .editorconfig  Cargo.toml
├─ crates/
│  ├─ launcher-domain/    ├─ launcher-app/    ├─ launcher-infra/
│  └─ launcher-cli/
├─ app/
│  ├─ src-tauri/          └─ ui/
├─ site/                  # página web (Astro)
├─ recipes/               # recetas de mods (JSON, revisables por PR; ver docs/RECETAS.md)
├─ scripts/               # check-layers, medición de tamaño y arranque
├─ docs/
│  ├─ PLANIFICACION.md  ARQUITECTURA.md  RENDIMIENTO.md  VERIFICAR-RELEASE.md
│  └─ decisiones/
├─ design/                # maquetas HTML: referencia visual
└─ .github/               # workflows, plantilla de PR, plantillas de issues
```

## 8. Recetas: dónde va cada cambio

**Agregar un cargador de mods (por ejemplo, Quilt)**
1. `domain/loader.rs`: nueva variante en `LoaderKind` (y en `Loader`, con la compilación que guarda la instancia), su prefijo de perfil y su lugar en `LoaderKind::MODDED`.
2. `infra/loaders/quilt.rs`: implementa `ModLoaderInstaller` (versiones soportadas, compilaciones de una versión, perfil).
3. Registrarlo en la raíz de composición: un `LoaderProfiles::new(quilt, ...)` más alrededor de la fuente de versiones.
4. Pruebas: pasa la batería de contrato de `ModLoaderInstaller` (`testing::mod_loader_contract`) con respuestas reales del servicio como *fixtures*; el compilador marca cada `match` sobre `Loader` que falte (instancias, DTO, errores).
5. Documentar y agregar al `CHANGELOG.md`. **No se toca el módulo de lanzamiento.**

**Agregar una recomendación nueva a "Mi PC"**
1. `domain/tuning/rules.rs`: regla pura (clase de la PC → valor recomendado y su "por qué" como clave de traducción), y su fila en `plan.rs`; un ajuste nuevo es una variante de `Setting`.
2. Prueba con perfiles de ejemplo (básico, medio, alto, GPU desconocida).
3. Si requiere escribir una clave nueva de `options.txt`, sumarla a `OptionKey` (`domain/tuning/options.rs`); el adaptador `infra/game_options.rs` ya sabe escribir cualquier clave sin tocar las demás.
4. Textos en `es.json` y `en.json`.

**Agregar una fuente de mods (por ejemplo, CurseForge)**
1. Implementar `ModSource` en `infra/` (como `infra/modrinth`): convertir lo que diga el servicio en los tipos de `domain/mods`, **descartando** lo que no se pueda verificar (un archivo sin hash fuerte y tamaño).
2. Pasar la batería `testing::mod_source_contract::check_mod_source_contract` con respuestas reales del servicio como *fixtures*.
3. Decisión registrada si suma un dominio de red; actualizar `AllowedHosts`, el README y la política de privacidad (`docs/FIRMA-DE-CODIGO.md` §5).
4. Registrarla en la raíz de composición. Los casos de uso y la verificación no cambian.

**Agregar una pantalla**
1. Carpeta nueva en `ui/src/features/` con su `README.md`.
2. Solo usa `lib/api`; estilos con tokens; textos en `i18n`.
3. Si necesita un dato nuevo del núcleo: caso de uso en `app`, comando delgado en `src-tauri`, tipo generado con `ts-rs`.

**Agregar un comando de Tauri**
1. DTO en `src-tauri/src/dto` con `ts-rs`.
2. El comando solo convierte datos y llama a un caso de uso.
3. Permiso mínimo en las *capabilities*.

## 9. Anti-patrones (se rechazan en la revisión)

- Lógica de negocio dentro de un comando de Tauri o de un componente.
- `domain` o `app` importando `reqwest`, `tokio`, `sysinfo` o `std::fs`.
- Módulos `utils`, `helpers` o `common`.
- Estado global o *singletons* ocultos: todo entra por parámetros o por la raíz de composición.
- Un puerto gigante (`Storage`) en lugar de varios chicos.
- Duplicar un tipo en Rust y en TypeScript a mano.
- Escribir una clase de error con un `String`.
- Hacer red o leer el disco desde una prueba unitaria.

## 10. Pruebas por capa

| Capa | Tipo de prueba | Con qué |
|---|---|---|
| `domain` | Unitarias, rápidas, puras | Datos de ejemplo en el propio test |
| `app` | Unitarias del caso de uso | Falsificaciones de `launcher_app::testing` |
| `infra` | De integración | Servidor HTTP falso (`wiremock`) y carpetas temporales |
| Puertos | De contrato | Una batería que corre contra **todas** las implementaciones, incluida la falsa |
| `ui` | De componentes y de flujo principal | Vitest; Playwright solo para el camino principal |

## 11. Versiones de Minecraft

| Pieza | Dónde | Qué hace |
|---|---|---|
| Reglas (`rules`) | `domain/version/rules.rs` | `is_allowed`: sin reglas permite; con reglas parte de "no" y decide la última regla que aplica (sistema, arquitectura, versión del sistema y *features* abiertas). |
| Modelo | `domain/version/{details,library,arguments,maven}.rs` | `VersionDetails` es un archivo tal cual; `ResolvedVersion` es la versión completa, con Java 8 por defecto si ningún archivo lo dice. |
| Herencia | `domain/version/inheritance.rs` | `merge(padre, hija)`. |
| Caso de uso | `app/usecases/resolve_version.rs` | Sigue `inheritsFrom` por el puerto `VersionSource`, con detección de ciclos y un máximo de 8 niveles. |
| Adaptador | `infra/mojang/{source,version_json}` | Busca la versión en el manifiesto, baja el JSON, comprueba el SHA-1 (puerto `Sha1Hasher`) y lo convierte. |

**Orden de la fusión por herencia** (igual que el launcher oficial):

- Valores sueltos (clase principal, Java, cliente, índice de recursos, logging): gana la hija; si no lo trae, se hereda.
- Librerías: primero las de la hija, después las del padre. Se descarta una del padre si la hija ya tiene la misma (grupo, artefacto y clasificador, en cualquier versión).
- Argumentos: primero los del padre, después los de la hija. Si la hija trae `minecraftArguments` (formato viejo), reemplaza a los del padre.

**Límites conocidos:**

- Las condiciones `os.version` son expresiones regulares en los archivos de Mojang. Solo se soporta un prefijo anclado y literal (`^10\.`); cualquier otro patrón no aplica nunca. La CLI no conoce la versión del sistema, así que esas reglas no aplican en ella.
- Algunas librerías de perfiles de cargadores (por ejemplo el propio `fabric-loader`) no publican SHA-1. El descargador las verifica con el `.sha1` de Maven (ver sección 12).

## 12. Instalación de una versión (H2)

| Pieza | Dónde | Qué hace |
|---|---|---|
| Plan | `domain/install/plan.rs` | `InstallPlan::for_version`: cliente, librerías de este sistema (natives como archivos, sin extraer), índice de assets y configuración de logging. `with_assets` suma los objetos del índice, sin repetidos. Cada archivo lleva URL, destino saneado, tamaño y hash esperado. |
| Disposición | `domain/install/layout.rs` | Rutas bajo `shared/` (`libraries/`, `assets/{indexes,objects,log_configs}/`, `versions/<id>/<id>.jar`), relativas a la carpeta de datos. Solo se arman con partes validadas. |
| Assets | `domain/install/assets.rs` | `AssetIndex` guarda solo hash y tamaño; el nombre de cada objeto nunca se vuelve ruta. URL: `https://resources.download.minecraft.net/<2 dígitos>/<hash>`. |
| Puertos | `app/ports` | `Downloader` (un intento verificado), `InstalledFiles` (tamaño y SHA-1 en flujo de lo que hay en disco), `AssetIndexSource`, `ProgressSink`, `Clock`, `Sleeper`. |
| Reintentos | `app/retry.rs` | `RetryingDownloader` envuelve cualquier `Downloader` con `RetryPolicy`. |
| Caso de uso | `app/usecases/install_version.rs` | `plan` (no escribe nada) e `install`: salta lo válido y baja el resto con concurrencia acotada (`app/concurrency.rs`, sin `tokio`). |
| Adaptadores | `infra/{download,files,app_paths,time}.rs`, `infra/mojang/asset_index.rs`, `infra/transport.rs` | Descarga en flujo, lectura del disco, carpeta de datos por sistema, espera y reloj reales, índice de assets y el transporte HTTP. |

**Seguridad del descargador:**

- Cada URL (también la del `.sha1`) se valida contra `AllowedHosts` y HTTPS **antes** de llegar al transporte. Las redirecciones se revalidan en cada salto, con un máximo de 5 (`http.rs`).
- El destino sale del plan, nunca de la respuesta del servidor, y es un `RelativePath`: no puede salir de la carpeta de datos.
- El cuerpo se baja en flujo a `<destino>.part`, con el SHA-1 calculado mientras llega y un búfer de escritura fijo de 64 KB. Si el servidor manda más bytes que el tamaño publicado se corta en el acto. Solo se renombra al destino si tamaño y hash coinciden; si no, o si se cancela, el `.part` se borra.
- **Librerías sin hash publicado** (Fabric): se baja primero el `.sha1` que el repositorio Maven publica junto al artefacto (máximo 1 KB, primer token, 40 dígitos hex) y se verifica el jar contra él. Si no existe, la instalación falla con `ChecksumUnavailable`: nunca se instala sin verificar. Esto detecta corrupción y cortes, pero **no** protege de un repositorio comprometido, porque el jar y su `.sha1` vienen del mismo servidor.

**Reintentos (`RetryPolicy::default`):** hasta 4 intentos por archivo, con esperas de 0,5 s, 1 s y 2 s (el doble cada vez, tope 8 s). Se reintenta ante errores de red, cortes a mitad del cuerpo, 5xx y 429 (respetando `Retry-After` en segundos, tope 30 s). Un hash o tamaño que no coincide se reintenta **una sola vez**. No se reintenta un 4xx, un dominio o una URL rechazados, una redirección rechazada, un `.sha1` ausente ni un error de disco. La cancelación se revisa antes de cada intento, en cada trozo recibido y antes de cada espera.

**Concurrencia y memoria:** 8 descargas a la vez por defecto (`--concurrency`). Cada una retiene un trozo de la respuesta y el búfer de 64 KB; los metadatos (manifiesto, JSON de versión, índice de assets, `.sha1`) se leen en memoria con un tope (8 MB, 1 KB para el `.sha1`).

**Idempotencia:** ver la decisión [0005](decisiones/0005-archivo-ya-instalado.md). Por defecto un archivo con el tamaño publicado no se vuelve a bajar; `--repair` hashea todo.

**Transporte para pruebas:** `HttpTransport` (`infra/transport.rs`) es un `GET` cuyo cuerpo llega por trozos. `ReqwestTransport` es el real; `FakeTransport` (solo en pruebas) responde de un guion, corta cuerpos a pedido y registra cada pedido, así se prueba que una URL rechazada nunca se pide.

**Límites conocidos:**

- Los natives, los assets `virtual` y Java se resuelven al lanzar (sección 13), no al instalar.
- El índice de assets se lee al planificar (en memoria, sin escribir) y se vuelve a bajar como archivo la primera vez que se instala: unos cientos de KB extra una sola vez.
- Un perfil que hereda (Fabric) no baja un cliente propio: usa el de su versión base (`shared/versions/<base>/<base>.jar`, ver sección 16). Los *natives* sí van por perfil.
- La escritura usa `std::fs` desde código `async`: son escrituras de 64 KB a la caché del sistema, más baratas que el salto a un hilo de `tokio::fs`. No se hace `fsync` por archivo.
- Dos instalaciones a la vez en la misma carpeta pueden pisarse el `.part` de un mismo archivo; no hay bloqueo entre procesos.

## 13. Lanzamiento (H3)

| Pieza | Dónde | Qué hace |
|---|---|---|
| Cuenta sin conexión | `domain/account.rs`, `app/accounts.rs` | `OfflineAccount`: UUID versión 3 del MD5 de `OfflinePlayer:<nombre>` (el mismo que calculan el juego y los servidores sin conexión), token `0` y tipo `legacy`. El MD5 entra por el puerto `Md5Hasher` (`infra/hash.rs`, crate `md-5`). |
| Runtime de Java | `domain/java_runtime.rs` y `java_runtime/listing.rs`, `app/usecases/install_runtime.rs`, `infra/mojang/runtime.rs` | Elige la plataforma (`windows-x64`, `mac-os-arm64`…; en ARM cae a x64 si no hay runtime propio, como el oficial), lee `all.json` y el manifiesto del componente (verificado por SHA-1 y tamaño), y baja los archivos `raw` con el mismo `Downloader` a `shared/runtimes/<componente>/`. Carpetas, permisos de ejecución y enlaces van por el puerto `RuntimeFiles` (en Windows un enlace es una copia). Decisión [0007](decisiones/0007-runtime-java-sin-comprimir.md). |
| Natives | `domain/launch/natives.rs`, puerto `NativesExtractor`, `infra/natives.rs` | Hasta 1.18 se desempaquetan los jars con clasificador de este sistema en `shared/versions/<id>/natives`, sin lo de `extract.exclude`. Desde 1.19 son librerías comunes en el classpath y LWJGL las desempaqueta solo: la carpeta queda vacía (el juego le agrega sus propios archivos). La carpeta lleva un registro `.infernales-natives` (los jars y el tamaño de cada archivo): si ya está completa para los mismos jars no se toca, porque un juego abierto tiene archivos de ahí abiertos y Windows no deja reemplazarla. |
| Assets legacy | `domain/install/assets.rs`, `domain/launch/command.rs`, `app/usecases/launch_game.rs` | Un índice `virtual` (el `legacy` de 1.6 a 1.7.2) se copia por nombre a `shared/assets/virtual/<índice>` (puerto `FileCopier`) y `${game_assets}` apunta ahí. Un índice `map_to_resources` (antes de 1.6) da `UnsupportedAssets` antes de bajar nada. |
| Multijugador sin conexión | `domain/launch/offline_services.rs` | Si las librerías de la versión incluyen `authlib` 2.1.x (1.16.5), el comando agrega `-Dminecraft.api.{auth,account,session,services}.host` con el servicio de permisos apuntando a `http://127.0.0.1:1`: sin eso el juego toma el 401 de `/privileges` como «todo prohibido» y deja «Multiplayer» en gris. Decisión [0021](decisiones/0021-multijugador-de-la-cuenta-sin-conexion-en-1-16.md). |
| Comando | `domain/launch/` | `build_launch_command`, función pura: argumentos de JVM de la versión (o los por defecto si no fija el classpath), `-Xmx`/`-Xms`, logging, clase principal y argumentos de juego, con las reglas y *features* del sistema. Rutas como texto del sistema (`HostPath`), separador de classpath por sistema. |
| Proceso | puerto `GameLauncher`, `infra/process.rs`, `app/usecases/start_game.rs`, `app/game_log.rs` | Lanza con `tokio::process`, argumentos en arreglo, sin consola en Windows (`CREATE_NO_WINDOW`), lee la salida línea por línea y guarda las últimas 5.000 en `GameLog`. |
| Salida legible | `domain/game_output.rs`, `app/usecases/start_game.rs` | `Log4jXmlDecoder`, regla pura y con estado: las versiones como la 1.7.10 escriben cada línea del log como un evento XML de log4j (`<log4j:Event level="INFO">` + `<log4j:Message><![CDATA[…]]>`, en varias líneas); el decodificador las vuelve `[INFO] mensaje` (más las líneas siguientes de un mensaje o de una excepción) y deja pasar tal cual todo lo demás. `RunningGame::next_event` lo aplica a la salida estándar, así que lo ven la consola de la app y la CLI. |
| Caso de uso | `app/usecases/launch_game.rs` | `preview` (no escribe) y `prepare`: arma el comando primero, instala versión y runtime, extrae natives, copia assets `virtual` y devuelve el comando. |
| CLI | `cli/play.rs` | `infernales-cli play --user <nombre> --version <id> [--dir] [--memory <MB>] [--print-command] [--dry-run]`. Desde el H4 juega la instancia que se llama como la versión (sección 14). |

**Variables del comando.** Se sustituyen todas las que usan los JSON reales: `auth_player_name`, `auth_uuid` (32 dígitos sin guiones), `auth_access_token` y `auth_session` (secretas), `auth_xuid` y `clientid` (vacías sin cuenta Microsoft), `user_type`, `user_properties` (`{}`), `version_name`, `version_type` (`release`), `game_directory`, `assets_root`, `game_assets`, `assets_index_name`, `natives_directory`, `library_directory`, `classpath`, `classpath_separator`, `launcher_name`, `launcher_version`, `resolution_width/height` (solo con resolución) y `path` (solo en el argumento de logging). **Un `${nombre}` sin valor es el error `MissingVariable`**: nunca llega texto roto al juego. Los argumentos con el token se muestran como `<hidden>`.

**Seguridad de la extracción.** Cada nombre de entrada pasa por `entry_action`, que usa `RelativePath`: `..`, rutas absolutas, letras de unidad y barras invertidas rechazan **todo** el archivo, igual que una entrada que sea un enlace. Se desempaqueta en `<natives>.part` y solo reemplaza a la carpeta final si todo salió bien. Topes: 64 MB por entrada y 256 MB por archivo.

**Proceso y memoria.** Cada línea se corta a 16 KB; un evento XML a medias se guarda como mucho 128 KiB (`MAX_EVENT_BYTES`) y, si lo pasa o el juego termina antes de cerrarlo, se muestra tal como llegó; el `GameLog` guarda las últimas 5.000 líneas en un búfer circular. Terminar el proceso es idempotente; después de la salida, `next_event` repite el mismo código.

**Límites conocidos:**

- La versión del sistema no se conoce, así que el par `-Dos.name=Windows 10 -Dos.version=10.0` de las versiones 1.13 a 1.18 no se agrega (solo afecta a cómo LWJGL nombra el sistema en esas versiones).
- Los argumentos de JVM extra del launcher oficial (G1 y afines) no se agregan: solo `-Xmx` y `-Xms`.
- Linux y macOS se prueban con los fixtures y en CI, pero no se lanzó el juego de verdad en esos sistemas.
- Dos juegos de la misma versión a la vez: los natives ya desempaquetados no se tocan (registro `.infernales-natives`), pero los dos comparten la carpeta `shared/versions/<id>/natives`; y si los dos instalan algo faltante a la vez pueden pisarse el `.part` (sección 12).
- Si el juego deja procesos hijos que heredan su salida, matar el juego no cierra la salida hasta que terminen.
- El runtime instalado no guarda su versión: si Mojang publica uno nuevo, los archivos cambiados se vuelven a bajar y los que ya no están quedan en disco.

## 14. Instancias, cuenta y app de escritorio (H4)

| Pieza | Dónde | Qué hace |
|---|---|---|
| Instancia | `domain/instance.rs` | `InstanceId` (16 dígitos hexadecimales, nombra la carpeta), `InstanceName` (1 a 32 caracteres, sin caracteres de ruta ni de control, sin `.` en los bordes, sin nombres reservados de Windows), `Loader` (`Vanilla` o `Fabric { loader_version }`), `Timestamp` (segundos Unix) e `Instance`. `library_order`: jugadas primero por última vez jugada, después por creación; el id desempata. |
| Puertos | `app/ports` | `InstanceRepository` (`list`, `get`, `save`, `delete`), `AccountStore` (`load`, `save`), `WallClock`, `InstanceIds` y `LegacyGameFolders`. Batería de contrato en `app/testing/store_contract.rs`, que corren los adaptadores JSON y las falsificaciones. |
| Casos de uso | `app/usecases/{instances,account,play_instance,version_instance}.rs` | `CreateInstance`, `ListInstances` (dañadas al final), `DeleteInstance` (pide un `DeleteConfirmation` y se niega si la instancia está ocupada), `RecordPlayed`, `GetAccount`, `SelectAccount`, `PlayInstance` (`install` y `play`) y `VersionInstance` (la instancia implícita de la CLI). |
| Actividad | `app/activity.rs` | `InstanceActivity`: como máximo una operación, un mantenimiento o un juego por instancia. Reservar devuelve un *lease* que libera la instancia al soltarse, también si hay un pánico. Las operaciones tienen un `OperationId` (`op-N`) y un `CancellationToken`. |
| Etapas | `app/ports/progress_sink.rs` | `ProgressSink::stage` anuncia `DownloadingVersion`, `DownloadingJava`, `ExtractingNatives` y `Starting`. `ThrottledProgress` deja pasar el cambio de etapa y el primer informe de la etapa nueva. |
| Log del juego | `app/game_log.rs` | `SharedGameLog` (las últimas 5.000 líneas, legibles mientras el juego corre) y `LogBatcher` (lotes cada 100 ms o 200 líneas). |
| Adaptadores | `infra/{instance_store,account_store,versioned_json,time,app_paths}.rs` | JSON con `schema_version` y escritura atómica; reloj de calendario, ids aleatorios e `INFERNALES_DATA_DIR`. |
| App de escritorio | `app/src-tauri/src/{state,commands,operations,events,error}.rs` | El contrato con la interfaz está en [`app/src-tauri/README.md`](../app/src-tauri/README.md). |

**`instance.json`** (versión 3), en `instances/<id>/`:

```json
{ "schema_version": 3, "id": "3f9a0c1d2e4b5a69", "name": "Survival", "minecraft_version": "1.20.1",
  "loader": { "type": "vanilla" }, "memory_mb": { "max": 2048 },
  "jvm_arguments": ["-XX:+UseG1GC"], "display": { "mode": "window", "width": 1280, "height": 720 },
  "created_at": 1764500000, "last_played": null }
```

`display` es `{ "mode": "game_default" }`, `{ "mode": "window", "width": …, "height": … }` o `{ "mode": "fullscreen" }`. La versión 1 no tenía `jvm_arguments` ni `display`: la migración los agrega con sus valores por defecto y no toca nada más (decisión [0011](decisiones/0011-ajustes-por-instancia.md)).

`loader` es `{ "type": "vanilla" }` o `{ "type": "fabric", "version": "0.20.1" }`. La versión 3 agregó la segunda forma; la migración de la 2 a la 3 no cambia nada más que el número, y así un launcher anterior no lee ni pisa una instancia con un cargador que no entiende (decisión [0014](decisiones/0014-cargador-en-la-instancia.md)).

**`accounts.json`** (versión 1), sin tokens; el UUID se deriva del nombre:

```json
{ "schema_version": 1, "selected": "Steve", "accounts": [{ "type": "offline", "name": "Steve" }] }
```

Difieren del boceto de `PLANIFICACION.md` 6.6: las fechas son segundos Unix y la memoria solo guarda el máximo, porque el mínimo se deriva (sección 13).

**Versiones del formato.** Un archivo de una versión anterior pasa en memoria por la tabla de migraciones (`versioned_json.rs`; hoy `instance.json` tiene dos: de la 1 a la 2 y de la 2 a la 3) y se reescribe en el formato nuevo la próxima vez que se guarda. Uno de una versión más nueva no se lee ni se pisa: la instancia aparece como dañada (`instance.unsupported_schema`) y la cuenta no se reemplaza. Un archivo dañado no se borra: la instancia aparece en la lista como `broken` y se puede borrar; una cuenta dañada se reemplaza al elegir un nombre nuevo. Los archivos de más de 1 MB se rechazan sin leerse.

**Escritura atómica.** Se escribe `<archivo>.tmp`, se sincroniza al disco y se renombra encima del original.

**Borrar una instancia** borra sus mundos. Tiene tres protecciones: la interfaz manda `confirm_deleting_worlds: true`, el caso de uso exige un `DeleteConfirmation`, y se niega si la instancia instala o juega. En disco, primero se renombra la carpeta a `<id>.deleting` (en Windows falla si el juego tiene un archivo abierto) y recién después se borra; si el borrado falla a mitad, la carpeta vuelve a su lugar. Todas las rutas salen de un `InstanceId` validado.

**Instancia implícita de la CLI.** `play` busca la instancia que se llama como la versión y la juega (la jugada más recientemente si hay varias). Si no existe, la crea y adopta la carpeta `instances/<versión>/game` que dejaba el H3, mundos incluidos, siempre que su nombre no sea un id y la carpeta nueva no exista. `--dry-run` no crea nada.

**App de escritorio.** `AppState` arma los adaptadores una sola vez y se registra con `app.manage`; no hay estado global. Instalar y jugar reservan la instancia, devuelven el id de la operación enseguida y trabajan en una tarea de `tauri::async_runtime`. El juego se sigue con `tokio::select!` sobre su salida, una señal de parada (`Notify`) y el temporizador del lote. Cerrar la ventana cancela las operaciones; si hay un juego, el proceso sigue sin ventana (se libera la WebView2) y termina con el último juego.

**Límites conocidos:**

- Abrir la app dos veces no comparte el estado: cada proceso cree que no hay operaciones ni juegos activos.
- Una versión que no existe se detecta al instalar o jugar, no al crear la instancia (crear no usa la red).
- Con la ventana cerrada y el juego abierto no hay ícono de bandeja: el proceso termina cuando termina el juego.
- Al terminar el juego desde el launcher, Windows informa el código de salida 1.

## 15. Ajustes, logs y operaciones sobre instancias (H5, núcleo)

| Pieza | Dónde | Qué hace |
|---|---|---|
| Argumentos de JVM | `domain/launch/jvm_arguments.rs` | `JvmArguments`: lista validada (hasta 32 de 256 caracteres, sin vacíos, sin caracteres de control, sin `-Xmx`/`-Xms`). |
| Ventana | `domain/launch/settings.rs`, `launch/command.rs` | `Resolution` (320 a 16.384 por lado) y `DisplayMode` (`GameDefault`, `Window`, `Fullscreen`). El comando agrega `--width/--height` o `--fullscreen` si la versión no los agregó (versiones modernas por la característica `has_custom_resolution`, viejas siempre). Los argumentos extra van después de la memoria. |
| Memoria según el equipo | `domain/launch/memory_advice.rs`, puerto `SystemMemory`, `infra/system_memory.rs` | `recommended_memory_mb` (la mitad de la RAM, entre 2 y 8 GB, nunca más de la mitad ni menos de 512 MB), `highest_memory_mb` (tres cuartos de la RAM) y `MemoryAdvice`, que acepta o rechaza un valor. Sin RAM conocida cae a 2.048 MB y 65.536 MB. Decisión [0009](decisiones/0009-memoria-del-equipo.md). |
| Ajustes de la instancia | `domain/instance.rs`, `app/usecases/change_instance.rs` | `InstanceSettings` (memoria, argumentos, ventana). `UpdateInstanceSettings` y `RenameInstance` reservan la instancia como mantenimiento: se niegan mientras instala o juega. |
| Duplicar | `app/usecases/duplicate_instance.rs`, puerto `GameFolderCopier`, `infra/game_folder_copier.rs` | `DuplicateInstance`: id nuevo, nombre dado, fecha nueva, mismos ajustes y copia de `game/` sin seguir enlaces, armada aparte y movida entera al final. |
| Abrir carpetas | `app/usecases/open_instance_folder.rs`, puerto `FolderOpener`, `infra/folder_opener.rs` | `game` o `logs`; el adaptador recibe una `RelativePath` y lanza el explorador del sistema sin shell. |
| Reparar | `app/usecases/play_instance.rs` | `PlayInstance::repair`: `install` con `Verification::Full`. |
| Ajustes del launcher | `domain/settings.rs`, `app/usecases/launcher_settings.rs`, puerto `SettingsStore`, `infra/settings_store.rs` | `Language`, `OnGameStart`, `LauncherSettings`; `GetSettings` (con el puerto `SystemLocale`, `infra/system_locale.rs`) y `UpdateSettings`. Decisión [0012](decisiones/0012-ajustes-del-launcher.md). |
| Logs del juego | `domain/game_log_file.rs`, `domain/log_redaction.rs`, `app/game_log_file.rs`, puerto `GameLogStore`, `infra/game_logs.rs` | Un archivo por partida, rotado a 10, acotado a 8 MiB y sin token ni carpeta del usuario. Decisión [0010](decisiones/0010-logs-del-juego-en-disco.md). |
| Ventana al abrir el juego | `app/src-tauri/src/game_window.rs` | Aplica `on_game_start`; ver su README. |

**`settings.json`** (versión 1), en la carpeta de datos, con escritura atómica:

```json
{ "schema_version": 1, "language": "es", "on_game_start": "keep_open" }
```

Mismas reglas de versión que `instance.json`: uno de un launcher más nuevo no se lee ni se pisa, y uno dañado se reemplaza al guardar. Leerlo nunca falla: sin archivo, o con uno inutilizable, se usan los valores por defecto (idioma del sistema si es `es` o `en`, si no `es`; `keep_open`).

**Falsificaciones** (en `launcher_app::testing`): `InMemorySettingsStore`, `FixedSystemMemory`, `FixedSystemLocale`, `RecordingGameFolderCopier` e `InMemoryGameLogs`, con las baterías de contrato `check_settings_store_contract` y `check_game_log_store_contract`.

**Límites conocidos:**

- El nombre de un log lleva la hora de inicio en UTC.
- Duplicar una instancia deja afuera los enlaces simbólicos de su carpeta de juego.
- La memoria total se lee una vez por ejecución; si el equipo cambia su RAM con la app abierta (una máquina virtual, por ejemplo) no se entera.
- El idioma del sistema en Windows sale de `reg query`; sin `PreferredUILanguages` usa el formato regional.
- `infernales-cli play` escribe el log de la partida como la app, pero no aplica `on_game_start` (no tiene ventana).

## 16. Cargadores de mods: Fabric (H6)

Un cargador no se instala con un programa: el servicio del cargador publica un **perfil**, un JSON de versión que hereda de la versión de Minecraft (`inheritsFrom`) y suma su clase principal, sus argumentos y sus librerías. Todo lo demás es lo de las secciones 11 a 13: se resuelve con la herencia, se instala con el mismo `Downloader` verificado y se lanza con el mismo comando.

| Pieza | Dónde | Qué hace |
|---|---|---|
| Tipos y reglas | `domain/loader.rs` | `LoaderKind` (`Vanilla`, `Fabric`), `LoaderVersion` (la compilación: letras, dígitos, `.`, `+`, `_`; sin `-`), `LoaderBuild` (`version`, `is_stable`), `latest_stable_build` (la primera estable de una lista de la más nueva a la más vieja) y la regla `choose_loader(LoaderWish, versión, disponibles)`: sin mods, vanilla; con mods, el primero de `LoaderKind::MODDED` que soporte la versión; si el jugador nombra uno, ese; si no hay, `NoLoaderForVersion`. Nombre del perfil: `fabric-loader-<compilación>-<minecraft>` (`profile_id` / `parse_profile_id`). |
| Instancia | `domain/instance.rs` | `Loader::Fabric { loader_version }` y `Instance::launch_version`: el perfil que se juega, o la versión de Minecraft sin cargador. |
| Cliente compartido | `domain/version/{details,inheritance}.rs`, `install/plan.rs`, `launch/classpath.rs` | `client_owner` (en el archivo) y `client_version` (en la versión resuelta): quién tiene el jar del cliente. El perfil no trae uno y usa `shared/versions/<base>/<base>.jar`. |
| Puerto | `app/ports/mod_loader_installer.rs` | `ModLoaderInstaller`: `kind`, `game_versions`, `builds(juego)` (más nueva primero; vacía si no lo soporta) y `profile(juego, compilación)`. Errores: `LoaderError` (`Unsupported`, `Unreachable`, `InvalidData`, `HostNotAllowed`). |
| Perfiles como versiones | `app/loader_profiles.rs` | `LoaderProfiles<L, V>`: una `VersionSource` que contesta los ids de perfil del cargador `L` y deja pasar los demás a `V`. Se compone en la raíz alrededor de la fuente de Mojang; `ResolveVersion`, `PlayInstance` y el lanzamiento no saben que existen los cargadores. |
| Elegir | `app/usecases/resolve_loader.rs` | `ResolveLoader`: `LoaderWish` → `Loader` con la última compilación estable. Sin mods no usa la red. |
| Jugar y reparar | `app/usecases/play_instance.rs` | Resuelve `instance.launch_version()`. Instalar y reparar traen la versión base, el perfil y sus librerías con el mismo instalador; reparar (`Verification::Full`) revisa todo, el perfil incluido. La primera línea del log de la partida nombra la compilación. |
| Adaptador | `infra/loaders/fabric.rs` | `FabricInstaller` sobre `meta.fabricmc.net` (`/v2/versions/game`, `/loader/<mc>`, `/loader/<mc>/<build>/profile/json`). `400` o `404` es "no soportado". Los segmentos de la dirección se codifican (`.` y `..` se rechazan). Decisión [0013](decisiones/0013-perfil-de-fabric-sin-hash.md). |
| Falsificación y contrato | `app/testing/{mod_loader,mod_loader_contract}.rs` | `InMemoryModLoader` y `check_mod_loader_installer_contract`, que corren contra la falsificación y contra `FabricInstaller` con respuestas reales (`infra/tests/fixtures/fabric/`). |
| CLI | `cli/{args,play,version_sources}.rs` | `play --loader vanilla\|fabric`; `version`, `install` y `play` entienden el id de un perfil (`fabric-loader-0.20.1-1.20.1`). Ctrl+C cancela una instalación en curso. |

**Qué baja una instancia de Fabric** (1.20.1 con 0.20.1): lo mismo que la vanilla (cliente, librerías, assets, Java) más las 8 librerías del perfil (ASM, Mixin, `intermediary`, `fabric-loader`). El cargador y `intermediary` no publican hash: se verifican con el `.sha1` de Maven (sección 12). El perfil se pide cada vez, no se guarda.

**Límites conocidos:**

- Sin conexión no se puede jugar una instancia de Fabric: el perfil se vuelve a pedir (decisión 0013).
- La compilación del cargador se elige al crear la instancia y no se actualiza; cambiar de cargador o de compilación no existe todavía.
- Borrar una instancia deja en disco el perfil y las librerías compartidas.
- Reparar vuelve a bajar siempre las dos librerías sin hash publicado (`fabric-loader` e `intermediary`, unos 2,5 MB): sin hash no hay con qué compararlas sin pedir su `.sha1`, y la verificación completa no confía en el tamaño.
- Una versión que Fabric no soporta (anterior a 1.14 y las que no tienen `intermediary`) se detecta al crear la instancia con Fabric, no al jugarla.
- El perfil sigue la compilación guardada, pero Fabric lo regenera: dos pedidos de la misma compilación pueden diferir en detalles (`releaseTime`).

## 17. Mods: Modrinth, instalación verificada y recetas (H6)

Los mods son **código de terceros que corre con los permisos del jugador** (ver [`SECURITY.md`](../SECURITY.md)). Todo lo que decide qué se instala es puro y vive en `domain`; los casos de uso lo manejan con las respuestas del servicio; los adaptadores solo hablan con el mundo.

| Pieza | Dónde | Qué hace |
|---|---|---|
| Identificadores | `domain/mods/ids.rs` | `ProjectId` (id o *slug*; ambos sirven en la dirección de Modrinth) y `ModVersionId`: de 1 a 64 letras, dígitos, `-` y `_`, así que ninguno puede cambiar una dirección. |
| Modelo | `domain/mods/project.rs` | `ModProject`, `ModVersion` (versiones de Minecraft, cargadores, archivos, dependencias, fecha), `ModFile` (**SHA-512 y tamaño obligatorios**), `Dependency` (`required`, `optional`, `embedded`, `incompatible`), `ModTarget` (versión y cargador de la instancia; nunca vanilla) y `select_version`: la última versión estable que sirva, o beta, o alfa, sin depender del orden de la lista. |
| Nombres de archivo | `domain/mods/file_name.rs` | `ModFileName`: el único camino a un archivo de `game/mods`. Ver la decisión [0017](decisiones/0017-instalacion-atomica-de-mods.md). |
| Plan y dependencias | `domain/mods/plan.rs` | `Resolution`: máquina de estados que maneja el caso de uso (`add_root`, `next_need`, `supply`). Sin ciclos (cada mod entra una vez), con topes (profundidad 6, 48 mods, 128 MiB por archivo, 512 MiB por plan), conflictos en los dos sentidos y contra lo ya instalado, versión fijada por el autor si sirve. Cada mod elegido se resuelve sobre una copia: si falla queda como `SkippedMod` con su motivo y no deja nada. `ModInstallPlan`: cada `PlanEntry` con su razón (`Chosen`/`Dependency`), quién la pidió y su acción (`Install`, `Replace`, `Keep`). |
| Lo instalado | `domain/mods/installed.rs` | `InstalledMod` (con `requires` e `incompatible`, para trabajar sin red), `InstalledMods`, los jars del jugador (`external_among`) y `plan_removal`: quién bloquea una baja (incluso de forma indirecta) y qué dependencias quedan huérfanas. |
| Recetas | `domain/mods/recipe.rs` | `Recipe` validada: id, textos en `es` y `en`, 1 a 16 mods sin repetir. |
| Búsqueda e íconos | `domain/mods/{search,icon}.rs` | `ModSearch` (texto recortado a 100 caracteres, página de hasta 50), `ImageKind::detect` (PNG, JPEG, GIF, WebP por los bytes) y `data_url`. |
| Puertos | `app/ports/{mod_source,instance_mods,mod_icons,recipe_catalog}.rs` | `ModSource` (buscar, proyecto, proyectos, versiones de un proyecto para una versión y cargador, versiones por id), `InstanceModsStore` (`mods.json`), `ModFiles` (listar, publicar todo o nada, quitar, limpiar la carpeta de paso), `ModIcons` y `RecipeCatalog`. |
| Casos de uso | `app/usecases/mods/` | `SearchMods`, `GetMod`, `PlanMods` (a partir de proyectos, de una receta o de actualizaciones), `InstallMods`, `ListInstanceMods`, `PlanModRemoval`, `RemoveMods`, `ListRecipes` y `GetModIcon`. |
| Adaptadores | `infra/{modrinth,mods_store,mod_files,mod_icons,recipes}` | Modrinth con caché de un minuto y espera ante `429` (decisión [0019](decisiones/0019-modrinth-user-agent-limites-y-cache.md)), `mods.json`, la carpeta de mods, la caché de íconos (decisión [0016](decisiones/0016-iconos-de-mods-desde-el-nucleo.md)) y las recetas embebidas ([`docs/RECETAS.md`](RECETAS.md)). |
| Falsificaciones y contrato | `app/testing/{mod_source,mod_source_contract,mods,mod_data}.rs` | `InMemoryModSource`, `InMemoryModsStore`, `InMemoryModFiles`, `InMemoryModIcons`, `InMemoryRecipes` y `check_mod_source_contract`, que corren contra la falsificación y contra `ModrinthSource` con **respuestas reales** (`infra/tests/fixtures/modrinth/`: sodium, iris, lithium, fabric-api, ferrite-core). |
| CLI | `cli/{mods,mods_args,mods_print}.rs` | `infernales-cli mods search\|plan\|install\|update\|list\|remove\|recipes`. |

**`mods.json`** (versión 1), en `instances/<id>/`, al lado de `instance.json` (no dentro de `game/`, para que el jugador no lo confunda con un mod); duplicar la instancia lo copia:

```json
{ "schema_version": 1,
  "mods": [ { "project": "YL57xq9U", "slug": "iris", "title": "Iris Shaders",
              "version": "s5eFLITc", "version_number": "1.7.6+1.20.1",
              "file_name": "iris-1.7.6+mc1.20.1.jar", "sha512": "f1337b04…", "size": 2726899,
              "reason": "chosen", "requires": ["AANobbMI"], "incompatible": [] } ] }
```

Mismas reglas de versión que `instance.json` (uno de un launcher más nuevo no se lee ni se pisa; uno dañado tampoco se reemplaza). Un registro ilegible daña **todo** el archivo, y `file_name` solo se acepta en la forma segura que escribe el launcher.

**Orden de una instalación** (todo o nada): resolver otra vez desde Modrinth → bajar y verificar (SHA-512 y tamaño) cada archivo en `instances/<id>/mods-staging/` → escribir `mods.json` → mover los archivos a `game/mods/` (si falla, restaurar el `mods.json` anterior) → borrar los reemplazados → borrar la carpeta de paso, siempre. Etapas que ve la interfaz: `resolving_mods` y `downloading_mods`. Instalar y actualizar reservan la instancia como una operación (como instalar el juego), con progreso y cancelación; quitar la reserva como mantenimiento y no usa la red.

**Seguridad de la interfaz.** Los comandos de instalar y actualizar reciben **solo ids**. Una dirección o un hash que mande la interfaz no existe en el contrato ni en los DTO, y los campos de más se ignoran. `get_mod_icon` entrega los íconos como `data:` para no aflojar la política de contenido.

**Límites conocidos:**

- No hay elección de versión de un mod: siempre se instala la mejor para la instancia (o la que fijó el autor de lo que lo necesita).
- Las dependencias de un mod se resuelven con dos pedidos cada una (proyecto y versiones); un plan típico queda muy por debajo de los 300 por minuto.
- No se lee el contenido del jar: dos mods de proyectos distintos que traen el mismo *mod id* de Fabric no se detectan antes de jugar (Fabric lo informa al arrancar).
- Cambiar la versión de Minecraft o el cargador de una instancia (hoy no existe) no revisa sus mods.
- Un `mods.json` que no coincide con la carpeta (el jugador borró un jar) se muestra como "falta el archivo"; instalarlo otra vez lo repara. Un jar del jugador con el mismo nombre que uno por instalar se respeta: el nuevo se llama `nombre-2.jar`.
- Mover los archivos de la carpeta de paso a la del juego es atómico por archivo, no del conjunto; si falla a la mitad se devuelven los ya movidos (con copia de lo que reemplazaron).
- Dos instalaciones a la vez en distintos procesos de la app no se coordinan (límite conocido de la sección 14).
- Solo Fabric y solo Modrinth. Forge, NeoForge y los packs `.mrpack` quedan para las historias E6-04, E6-05 y E9-04.

## 18. Mi PC y configuración automática (H6c, núcleo)

Detectar la PC, calificarla y recomendar (o aplicar) una configuración por instancia, con copia y "Deshacer". Es el núcleo y los comandos: la pantalla la hace otra sesión sobre el contrato de [`app/src-tauri/README.md`](../app/src-tauri/README.md).

| Pieza | Dónde | Qué hace |
|---|---|---|
| Perfil | `domain/hardware.rs` | `HardwareProfile`: procesador (nombre y núcleos lógicos), memoria, placas de video, disco y pantalla; **todo opcional**. `corrected_with` pone encima la corrección del jugador; `checked` valida y limpia lo que el jugador escribe (también lo que devuelve un lector: la prueba de contrato lo exige). |
| Tabla de GPU | `domain/hardware/gpu.rs` | `GPU_FAMILIES`: datos públicos, una fila por familia (marcador de texto y, si hace falta, rango de modelo) con una clase `Integrated < Basic < Mid < High`. La primera fila que coincide gana. Un nombre fuera de la tabla no tiene clase y cuenta como integrado. Una portátil con dos placas se juzga por la mejor. |
| Clase de la PC | `domain/tuning/tier.rs` | `assess`: `PcTier` `Basic < Medium < High` y **una línea de explicación por parte** (placa, memoria, núcleos). Manda la parte más débil que se conoce: placa integrada o no reconocida → básica; RAM menor de 6 GB → básica, menor de 11 GB → como mucho media; menos de 4 núcleos lógicos → básica, menos de 8 → como mucho media. Lo que no se pudo leer (RAM, núcleos) no limita; la placa desconocida sí. Sin ningún dato: básica. |
| Reglas | `domain/tuning/rules.rs`, `jvm_flags.rs` | Una función pura por ajuste, con su tabla: memoria (2.048 / 4.096 / 6.144 MB, nunca más que el consejo de la RAM de la decisión [0009](decisiones/0009-memoria-del-equipo.md)), argumentos de JVM, `renderDistance` (8 / 12 / 16), `maxFps` (60 / 120 / sin límite), `particles` (menos solo en básica), `graphicsMode` (rápido en básica, detallado en el resto) y la receta de mods de rendimiento. |
| Plan | `domain/tuning/plan.rs`, `recommendation.rs` | `build_plan(perfil, ajustes actuales)` → una `Recommendation` por `Setting`, en orden: valor actual, valor recomendado, motivo (`Reason`: clave de traducción y sus valores) y `is_applicable`. `is_change` dice si aplicarla cambiaría algo. |
| Cambios | `domain/tuning/changes.rs` | `TuningChanges::select(plan, filas tildadas)` → los cambios exactos, repartidos por destino: memoria y argumentos (`instance.json`), líneas de `options.txt`, y la receta de mods a ofrecer. Una fila que no cambia nada no entra: aplicar dos veces no hace nada la segunda. |
| Puertos | `app/ports/{hardware_probe,hardware_correction_store,game_options_store,tuning_backups}.rs` | `HardwareProbe` (sin error: lo que no se lee queda sin dato), `HardwareCorrectionStore`, `GameOptionsStore` (`read` y `update`) y `TuningBackups` (`create`, `latest`, `restore`, `discard`). La RAM sigue viniendo de `SystemMemory`. |
| Casos de uso | `app/usecases/tuning/` | `DetectHardware` (nunca falla: un archivo de correcciones ilegible se ignora), `CorrectHardware`, `RecommendTuning`, `ApplyTuning` y `UndoTuning`. |
| Adaptadores | `infra/{hardware_probe,hardware_store,game_options,tuning_backups}.rs` | Lectura local del sistema (decisión [0022](decisiones/0022-lectura-del-hardware.md)), `hardware.json`, `options.txt` y las copias. |
| Falsificaciones y contrato | `app/testing/{tuning,tuning_contract}.rs` | `FixedHardwareProbe`, `InMemoryHardwareCorrections`, `InMemoryGameOptions`, `InMemoryTuningBackups` y las baterías `check_hardware_probe_contract`, `check_hardware_correction_store_contract`, `check_game_options_store_contract` y `check_tuning_backups_contract`. |
| Comandos | `src-tauri/src/commands/tuning.rs` | `detect_hardware`, `correct_hardware`, `recommend_tuning`, `apply_tuning` y `undo_tuning`. Corren en un hilo para trabajo bloqueante. |

**Garantías de aplicar.**

- **Solo lo tildado y solo esa instancia.** La interfaz manda los **nombres** de las filas tildadas; los valores se vuelven a calcular en el núcleo.
- **Copia antes de escribir.** `instances/<id>/tuning-backups/<segundos Unix>/` guarda `instance.json` y `options.txt` byte por byte (sin `options.txt` si el juego todavía no lo escribió). Se arma como `.part` y se renombra al terminar. Si una escritura falla a medias, se restaura la copia y se descarta. "Deshacer" restaura la última copia **exacta** (si no había `options.txt`, lo borra) y la consume: deshacer dos veces vuelve dos cambios atrás. No se hace nada si no hay nada que cambiar, así que no se acumulan copias vacías.
- **Los mods nunca se instalan acá.** Tildar la fila de mods no escribe nada y devuelve `mod_recipe`; la interfaz sigue con `plan_mod_install` y `install_mods`, que muestran el resumen y piden confirmación. La fila solo es aplicable en una instancia con cargador.
- **No con el juego ocupado.** Mismo `InstanceActivity` que cambiar los ajustes: se rechaza si la instancia instala o juega.
- **`options.txt` es del juego.** El adaptador cambia solo las líneas pedidas (`renderDistance`, `maxFps`, `particles`, `graphicsMode`) y conserva todo lo demás: el orden, los saltos de línea del archivo (el juego escribe CRLF en Windows), la marca de orden de bytes y las claves que no conoce. Una clave que falta se agrega al final; si el archivo no existe, se crea. Un valor que no es el número de siempre (las versiones nuevas podrían escribir un nombre, como `"all"`) **no se pisa**: esa fila no aparece. Un archivo que no es texto UTF-8, o de más de 1 MiB, se rechaza y no se toca.
- **Sin red.** Ningún módulo de esta lista nombra un crate de red, un socket ni el transporte HTTP; una prueba (`the_hardware_modules_cannot_reach_the_network`) lo vigila (E10-07). Nada corre al arrancar: se lee cuando alguien lo pide y la respuesta se guarda por ejecución.

**`hardware.json`** (versión 1), en la carpeta de datos: solo las partes que el jugador corrigió. Mismas reglas de versión que `settings.json`; un valor que `checked` no aceptaría lo daña.

```json
{ "schema_version": 1, "memory_mb": 16384, "gpu_names": ["NVIDIA GeForce RTX 3060"],
  "disk": "ssd", "screen": { "width": 2560, "height": 1440 } }
```

**Límites conocidos:**

- Es una recomendación, no una garantía de FPS. La tabla de GPU es aproximada (clases, no benchmarks) y no conoce todas las placas; una que no reconoce se trata con prudencia y el jugador puede corregirla.
- En Windows no se lee el tipo de disco ni la pantalla (no hay forma barata sin `unsafe`); quedan sin dato y se pueden corregir a mano. El disco no cambia ninguna regla hoy.
- Linux y macOS compilan pero **no se corrieron en máquinas reales**: sus lectores de texto se prueban con salidas guardadas. En macOS no se lee el disco.
- Una portátil con placa integrada y dedicada se juzga por la mejor, aunque el juego se abra con la integrada: no hay forma de saber cuál usa Windows para Java.
- Si no existe `options.txt` (instancia nueva), aplicar lo crea con las claves pedidas; el juego completa el resto al abrir. No se probó con un juego real: deshacer lo borra si no existía.
- Los núcleos son los lógicos que informa el sistema (puede ser menos si el proceso tiene afinidad limitada).
- Hay una copia por cada cambio y no se podan: son unos pocos KB.
- Reglas fijas por clase: no miran los mods instalados, la versión de Minecraft ni el tamaño de la pantalla.
