# src-tauri

Raíz de composición de la app de escritorio. Crate `infernales-app`.

- `main.rs`: arma los adaptadores reales, los inyecta en los casos de uso y registra los comandos.
- `commands.rs` y `commands/`: comandos **delgados**: convierten datos, llaman a un caso de uso y devuelven un DTO.
- `dto.rs` y `dto/`: las formas que ve la interfaz. De acá se generan los tipos de TypeScript (`ts-rs`) en `ui/src/lib/api/generated/`.
- `error.rs`: `UiError { code, params }`. El `code` es una clave de traducción (`catalog.unreachable`), nunca texto.
- `game_window.rs`: qué hace la ventana cuando el juego abre y cuando cierra (`on_game_start`). La decisión es una función pura; solo dos funciones finas tocan las ventanas.
- `capabilities/default.json`: permisos de la ventana: escuchar y dejar de escuchar eventos (`core:event:allow-listen` y `allow-unlisten`) y leer la versión de la app (`core:app:allow-version`, para el panel "Acerca de" de Ajustes). No hay plugins.
- `tauri.conf.json`: una sola ventana y CSP estricta (solo recursos propios; sin red desde la interfaz).

## Contrato con la interfaz

La interfaz lo consume **solo** a través de `ui/src/lib/api/` (`index.ts`), que tipa cada comando y evento (`contract.ts`). Los nombres de los argumentos son `snake_case`, igual que los campos de los DTO.

### Comandos

Todos devuelven el resultado o fallan con un `UiError`.

| Comando | Argumentos | Resultado | Notas |
|---|---|---|---|
| `list_versions` | `kinds: VersionKindDto[] \| null` | `VersionDto[]` | Solo `release` si `kinds` es `null`. |
| `instance_limits` | — | `InstanceLimitsDto` | Los límites del formulario, según **este equipo**: `total_memory_mb` (`null` si no se pudo leer), `recommended_memory_mb` (la mitad de la RAM, entre 2048 y 8192, nunca más de la mitad; es también `default_memory_mb`), `min_memory_mb` **512** y `max_memory_mb` (tres cuartos de la RAM; **65536** si no se pudo leer). Además: nombre de hasta `max_name_length` (**32**) caracteres, hasta `max_jvm_arguments` (**32**) argumentos de JVM de hasta `max_jvm_argument_length` (**256**) caracteres y lados de ventana entre `min_window_side` (**320**) y `max_window_side` (**16384**). La RAM se lee la primera vez y no cambia mientras la app está abierta. |
| `list_instances` | — | `InstanceEntryDto[]` | Unión etiquetada: `{ status: "ok", instance }` o `{ status: "broken", id, error }` (archivo dañado, ausente o de un esquema más nuevo). **Orden:** las jugadas primero, por última vez jugada descendente; después las nunca jugadas, por creación descendente; al final las dañadas. |
| `create_instance` | `request: NewInstanceDto` | `InstanceDto` | `memory_mb: null` usa `recommended_memory_mb`; un valor por encima de `max_memory_mb` falla con `instance.memory_above_computer`. Nace sin argumentos de JVM y con la ventana del juego. No descarga ningún archivo del juego. Con `loader: "fabric"` consulta una vez el servicio de Fabric y fija la última compilación **estable** para esa versión de Minecraft (`loader_version` de la instancia); si Minecraft no la soporta falla con `loader.unsupported_version`, y sin red, con `loader.unreachable`. Con `loader: "vanilla"` no usa la red. |
| `update_instance_settings` | `instance_id`, `settings: InstanceSettingsDto` | `InstanceDto` | Reemplaza **todo** junto: `memory_mb`, `jvm_arguments` (una lista, un argumento por ítem; se recortan los espacios de los bordes; sin vacíos, sin saltos de línea ni caracteres de control, sin `-Xmx`/`-Xms`) y `display`. Aplica en el próximo arranque. Se rechaza si la instancia instala, repara o juega. |
| `rename_instance` | `instance_id`, `name` | `InstanceDto` | Solo cambia la etiqueta; el id y la carpeta no cambian. Mismas reglas de nombre que al crear y mismo rechazo si está ocupada. |
| `duplicate_instance` | `instance_id`, `name` | `InstanceDto` | Copia la instancia **con sus mundos** (`game/`; los logs no) bajo un id nuevo. Puede tardar con mundos grandes: la promesa se resuelve al terminar. Se rechaza si el origen instala, repara o juega. No sigue enlaces simbólicos. |
| `open_instance_folder` | `instance_id`, `kind: "game" \| "logs"` | `null` | Abre la carpeta en el explorador del sistema (la crea vacía si todavía no existe). Funciona también con instancias dañadas; `instance.not_found` si no existe; `folder.unavailable` si no hay explorador. |
| `get_settings` | — | `SettingsDto` | `{ language: "es" \| "en", on_game_start: "keep_open" \| "minimize" \| "close" }`. Nunca falla por un archivo inutilizable: sin archivo (o dañado, o de un launcher más nuevo) devuelve los valores por defecto: el idioma del sistema si es `es` o `en`, si no `es`; `keep_open`. |
| `update_settings` | `settings: SettingsDto` | `SettingsDto` | Guarda las dos claves juntas en `settings.json`. `settings.unsupported_schema` si el archivo es de un launcher más nuevo. |
| `delete_instance` | `instance_id`, `confirm_deleting_worlds: bool` | `null` | **Borra los mundos.** Sin `true` falla con `instance.confirmation_required`. Funciona también con instancias dañadas. Se rechaza si la instancia tiene una operación o un juego activo. |
| `get_account` | — | `AccountDto \| null` | `null` hasta que se elige un nombre. |
| `set_account` | `name` | `AccountDto` | Cuenta sin conexión; el UUID se deriva del nombre. No hay tokens. |
| `install_instance` | `instance_id` | `OperationId` | Vuelve enseguida. Instala versión, Java y natives. Falla en el acto con `instance.not_found`, `instance.corrupt`, `operation.already_running` o `game.already_running`. |
| `repair_instance` | `instance_id` | `OperationId` | Vuelve enseguida. Verifica el SHA-1 de **todos** los archivos (versión, librerías, recursos y runtime de Java) y baja de nuevo lo que falta o está dañado; no toca mundos, opciones ni mods. Reporta igual que `install_instance` (mismas etapas, mismos eventos, mismos errores al invocarse). No pide cuenta. |
| `play_instance` | `instance_id` | `OperationId` | Vuelve enseguida. Instala lo que falta y abre el juego. Falla en el acto por los mismos motivos que `install_instance`; sin cuenta elegida, la operación empieza y termina `failed` con `account.missing` antes de cualquier etapa. |
| `cancel_operation` | `operation_id` | `null` | Pide que pare; la operación termina con `cancelled`. |
| `stop_game` | `instance_id` | `null` | Termina el juego; llega `game-state` con `exited`. |
| `get_game_log` | `instance_id` | `LogLineDto[]` | Las últimas 5000 líneas del juego de esa instancia en esta sesión, la más vieja primero. |

**Instancias.** El `id` son 16 dígitos hexadecimales en minúscula, creado por el núcleo; es el nombre de la carpeta (`<datos>/instances/<id>/`). El nombre es solo una etiqueta (no tiene que ser único): de 1 a 32 caracteres después de quitar espacios de los bordes, sin `\ / : * ? " < > |` ni caracteres de control, sin empezar ni terminar con `.`, y sin nombres reservados de Windows (`CON`, `PRN`, `AUX`, `NUL`, `COM1`–`COM9`, `LPT1`–`LPT9`, con o sin extensión). El cargador es `vanilla` o `fabric` (ver "Cargadores de mods").

**Cargadores de mods.** `InstanceDto.loader` es `"vanilla" | "fabric"` y `InstanceDto.loader_version` la compilación de Fabric Loader con la que la instancia juega (`"0.20.1"`), o `null` sin cargador. `NewInstanceDto.loader` pide uno; el núcleo elige la compilación, la interfaz no. Una instancia de Fabric se instala, se juega, se repara, se renombra, se duplica y se borra con los mismos comandos que una vanilla: instalar y reparar traen también el perfil de Fabric y sus librerías (reparar verifica sus hashes), y el cliente de Minecraft se comparte con la versión base. Cambiar el cargador de una instancia que ya existe no está en el contrato.

*Lo que va a necesitar la interfaz* (todavía no existe, lo agrega la historia de las pantallas): un comando `list_loaders { version }` que devuelva, para una versión de Minecraft, los cargadores que la soportan y la compilación recomendada de cada uno (`[{ loader: "fabric", recommended_version: "0.20.1" }]`, vacío si ninguno la soporta), para ofrecer "Elegí por mí", deshabilitar Fabric en versiones viejas y explicarlo antes de crear; y, para "Elegí por mí", aceptar `auto` en `NewInstanceDto.loader` (el núcleo ya tiene la regla `choose_loader` y el caso de uso `ResolveLoader` con `LoaderWish::Mods`). El servicio solo se consulta a pedido, al elegir la versión o al crear; nunca en segundo plano.

**Ajustes de una instancia.** `InstanceDto` trae `jvm_arguments: string[]` y `display`, una unión etiquetada por `mode`: `{ mode: "game_default" }`, `{ mode: "window", width, height }` o `{ mode: "fullscreen" }`. Cada instancia guardada antes del H5 se lee con `jvm_arguments: []` y `display: { mode: "game_default" }`. En el juego, `window` agrega `--width` y `--height` (en las versiones modernas por la característica `has_custom_resolution`, en las viejas directo) y `fullscreen` agrega `--fullscreen`. Los argumentos extra van después de los de memoria.

### Operaciones

- Una operación es una instalación o un "jugar". La identifica un `OperationId` (texto) que crea el núcleo y devuelve **antes** de empezar, así la interfaz puede filtrar los eventos por id.
- **Una instancia tiene como máximo una operación activa.** Otra llamada falla con `operation.already_running`. Si el juego de la instancia está abierto, `install_instance` y `play_instance` fallan con `game.already_running`.
- Instalar, reparar y jugar son operaciones: todas devuelven un `OperationId`, reservan la instancia y emiten los mismos eventos. Cambiar ajustes, renombrar, duplicar y borrar reservan la instancia un momento y se niegan si está ocupada.
- Cada operación emite `operation-progress` mientras avanza y **un solo** `operation-finished` al final. Después de ese evento, la instancia queda libre.
- **Qué significa que termine `play_instance`:** emite `game-state` con `starting` y después con `running` cuando el proceso del juego existe, y enseguida `operation-finished` con `completed`. De ahí en adelante, la vida del juego se cuenta **solo** con `game-state` y `game-log`. Si algo falla antes de que el proceso exista, termina con `failed` y su error; no hay `running` ni `exited` (si falló al crear el proceso, llegó un `starting` suelto: la interfaz se guía por `operation-finished`).

### Eventos

| Evento | Carga | Cuándo |
|---|---|---|
| `infernales://operation-progress` | `OperationProgressEvent { operation_id, instance_id, stage, files_done, files_total, bytes_done, bytes_total, current }` | Como máximo unas 10 por segundo, más una en cada cambio de etapa. `stage`: `downloading_version`, `downloading_java`, `extracting_natives`, `starting`. Los contadores son de la etapa actual. `current` es la ruta relativa a la carpeta de datos del archivo en curso, o `null`. |
| `infernales://operation-finished` | `OperationFinishedEvent { operation_id, instance_id, outcome, error }` | Una vez por operación. `outcome`: `completed`, `cancelled` o `failed` (con `error`). |
| `infernales://game-state` | `GameStateEvent { instance_id, state, exit_code }` | `starting` → `running` → `exited`. `exit_code` solo con `exited`, si el sistema lo informa. |
| `infernales://game-log` | `GameLogEvent { instance_id, lines }` | Salida del juego en lotes: cada 100 ms o 200 líneas, lo que pase primero. Cada línea se corta a 16 KB. |

### Códigos de error

Cada `code` es una clave de `ui/src/lib/i18n/{es,en}.json`. Entre paréntesis, los `params`.

- **Generales:** `app.unknown_error`, `storage.failed`, `network.host_not_allowed (host)`.
- **Cargadores de mods:** `loader.unsupported_version (game)` (ningún cargador soporta esa versión de Minecraft), `loader.no_stable_build (game)`, `loader.build_unavailable (game, build)`, `loader.unreachable`, `loader.invalid_data`. Si el servicio está en un dominio no permitido llega `network.host_not_allowed (host)`.
- **Catálogo y versiones:** `catalog.unreachable`, `catalog.invalid_data`, `catalog.host_not_allowed (host)`, `version.invalid_id`, `version.not_found (id)`, `version.unreachable`, `version.hash_mismatch`, `version.invalid_data`, `version.invalid_inheritance`.
- **Descargas** (todas con `file`, relativo a la carpeta de datos): `download.invalid_url`, `download.redirect_refused`, `download.not_found`, `download.rejected (status)`, `download.server_error (status)`, `download.rate_limited`, `download.interrupted`, `download.hash_mismatch`, `download.size_mismatch`, `download.checksum_unavailable`.
- **Recursos, Java y natives:** `assets.unreachable`, `assets.hash_mismatch`, `assets.invalid_data`, `runtime.not_published (component)`, `runtime.unreachable`, `runtime.hash_mismatch`, `runtime.invalid_data`, `natives.invalid_archive (archive)`.
- **Lanzamiento y proceso:** `launch.missing_variable (name)`, `launch.unsupported_version`, `launch.unsafe_name (name)`, `process.java_missing`, `process.java_not_executable`, `process.start_failed`, `process.io`.
- **Instancias:** `instance.name_empty`, `instance.name_too_long (max)`, `instance.name_invalid_character (character)`, `instance.name_reserved`, `instance.invalid_memory (min, max)`, `instance.memory_above_computer (max)`, `instance.jvm_argument_empty`, `instance.jvm_argument_too_long (max)`, `instance.jvm_argument_control_character`, `instance.jvm_argument_memory (argument)`, `instance.jvm_too_many_arguments (max)`, `instance.invalid_resolution (min, max)`, `instance.not_found`, `instance.corrupt`, `instance.unsupported_schema (version)`, `instance.confirmation_required`.
- **Cuenta:** `account.name_length (min, max)`, `account.name_invalid_character (character)`, `account.corrupt`, `account.unsupported_schema (version)`, `account.missing` (jugar sin haber elegido nombre).
- **Ajustes y carpetas:** `settings.corrupt`, `settings.unsupported_schema (version)`, `folder.unavailable`. Las fallas de cambiar, renombrar y duplicar por una instancia ocupada llevan además `instance_id`.
- **Operaciones y juego:** `operation.already_running (instance_id)`, `operation.not_found`, `operation.cancelled`, `game.already_running (instance_id)`, `game.not_running`.

## Qué hace la ventana al abrir el juego (`on_game_start`)

Es un ajuste del launcher (`get_settings` / `update_settings`) que se lee cada vez que un juego abre:

| Valor | Al abrir el juego | Al cerrarse el juego |
|---|---|---|
| `keep_open` (por defecto) | La ventana no se toca. | Nada. |
| `minimize` | La ventana se minimiza. | Si era el último juego abierto y la ventana sigue minimizada, vuelve a mostrarse y toma el foco. Si el jugador ya la restauró, no se le quita el foco. |
| `close` | La ventana se cierra (se libera el WebView2, lo que más memoria usa). El juego sigue y el launcher queda **sin ventana** hasta que termina el último juego, y entonces sale. Si otra instancia todavía instala o repara, la ventana no se cierra, porque cerrarla cancelaría ese trabajo. | El launcher sale si ya no queda nada. |

Cerrar la ventana a mano se comporta como `close`.

## Cerrar la ventana

- Si no hay ningún juego abierto, cerrar la ventana cierra la app. Una instalación en curso se cancela.
- **Si hay un juego abierto, el juego sigue.** La ventana se destruye (se libera el WebView2, que es lo que más memoria usa) y el proceso del launcher queda **sin ventana y sin ícono de bandeja** hasta que el juego cierra; en ese momento termina. Las operaciones en curso se cancelan igual.

## Carpeta de datos

Por defecto, la del sistema (`%APPDATA%\Infernales` en Windows). La variable de entorno **`INFERNALES_DATA_DIR`** la reemplaza por otra (ruta absoluta); sirve para probar la app de punta a punta con una carpeta temporal sin tocar la real.

## Logs de cada partida

Cada partida escribe `<datos>/instances/<id>/logs/infernales-AAAA-MM-DD_HH-MM-SS.log` (hora UTC) con lo mismo que ve el jugador en la consola. Se conservan los **10** últimos por instancia, cada uno hasta **8 MiB**, y no llevan el token de la sesión ni la carpeta del usuario fuera de la carpeta de datos (decisión 0010). Se abren con `open_instance_folder` y `kind: "logs"`.

## Límites conocidos

- Abrir la app dos veces no comparte el estado entre los dos procesos: cada uno cree que no hay operaciones ni juegos activos. Una sola instancia de la app queda para más adelante.

## Agregar un comando

1. DTO en `dto/` con `#[derive(TS)]`.
2. Comando en `commands/` que solo convierte y llama a un caso de uso.
3. Registrarlo en `generate_handler!`, sumarlo a `Commands` en `ui/src/lib/api/contract.ts`, a su función en `index.ts` y al backend simulado (`ui/src/lib/api/mock/`).
4. `cargo test -p infernales-app` regenera los tipos.

## Qué NO es

No tiene lógica de negocio, ni acceso directo a red o disco.
