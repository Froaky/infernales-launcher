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
| `list_loaders` | `version` | `LoaderOptionDto[]` | Los cargadores de mods que soportan esa versión, cada uno con su compilación estable recomendada. Consulta el servicio del cargador una vez; `[]` si ninguno la soporta. |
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

### Comandos de mods

Los comandos de instalar y actualizar reciben **solo ids** (instancia, proyectos, receta): ninguna dirección, nombre de archivo ni hash. El núcleo vuelve a pedirlo todo a Modrinth. `search_mods` y los `plan_*` consultan a Modrinth **cuando se los llama** (nunca en segundo plano); `list_*`, `plan_mod_removal`, `remove_mods` y `list_recipes` no usan la red. Un proyecto se nombra por su `id` (lo que devuelven los resultados); el *slug* también sirve.

| Comando | Argumentos | Resultado | Notas |
|---|---|---|---|
| `search_mods` | `instance_id`, `query: ModQueryDto` (`text`, `order`: `relevance` \| `downloads` \| `follows` \| `newest` \| `updated`, `offset`, `limit` hasta 50) | `ModSearchResultsDto` | Mods que sirven para la versión de Minecraft y el cargador de la instancia, con `total` y cuáles ya están instalados (`installed`). `mods.instance_without_loader` si la instancia es vanilla. |
| `get_mod` | `instance_id`, `project_id` | `ModDetailDto` | El proyecto, la versión que se instalaría (`null` si no tiene ninguna para la instancia) y lo instalado. |
| `get_mod_icon` | `project_id` | `string` (`data:image/...;base64,...`) | Decisión 0016. Falla con `mods.no_icon` o `mods.icon_unavailable`: la interfaz muestra un marcador. |
| `list_recipes` | — | `RecipeDto[]` | Nombre, descripción y mods de cada receta, en `es` y `en`. |
| `plan_mod_install` | `instance_id`, `selection: ModSelectionDto` (`{ kind: "projects", project_ids }` o `{ kind: "recipe", recipe_id }`) | `ModPlanDto` | **El resumen "Para instalar"**: cada mod con su versión, tamaño, razón (`chosen` o `dependency`), quién lo pidió y su acción (`install`, `replace`, `keep`); más `skipped` (mods dejados afuera, con motivo) y los bytes a bajar. No cambia nada. |
| `plan_mod_updates` | `instance_id`, `project_ids: string[] \| null` | `ModPlanDto` | `null` es "actualizar todo". |
| `install_mods` | `instance_id`, `selection` | `OperationId` | Vuelve enseguida. Operación como `install_instance`: eventos de progreso (etapas `resolving_mods` y `downloading_mods`) y `operation-finished`, que trae el informe en `mods` (`ModInstallReportDto`). Falla en el acto con `operation.already_running`, `game.already_running` o `instance.not_found`. Cancelable con `cancel_operation`: no queda ningún archivo. |
| `update_mods` | `instance_id`, `project_ids: string[] \| null` | `OperationId` | Igual que `install_mods`. |
| `list_instance_mods` | `instance_id` | `InstanceModsDto` | `installed` (con `is_present`: `false` si el jugador borró el archivo) y `external` (los `.jar` del jugador, que Infernales nunca toca). |
| `plan_mod_removal` | `instance_id`, `project_ids` | `ModRemovalPlanDto` | `blocked` (quién los necesita), `orphans` (dependencias que quedarían sin uso) e `is_allowed`. |
| `remove_mods` | `instance_id`, `project_ids`, `remove_orphans: bool` | `ModRemovalDto` | Se rechaza con `mods.removal_blocked` si otros mods los necesitan, o con `operation.already_running` / `game.already_running`. Borra primero los archivos y después los registra. |

**Lo que va a necesitar la sesión de pantallas** (no hay pantallas todavía; el simulador contesta lo mínimo en `lib/api/mock/mock-mods.ts`):

- **Instancia con mods:** la pantalla de mods se muestra solo si `InstanceDto.loader !== "vanilla"`. Para una vanilla, `search_mods` y compañía fallan con `mods.instance_without_loader`: ofrecer "crear una instancia con Fabric" (E9-02) con `create_instance` y `loader: "fabric"`.
- **Buscador:** `search_mods` con paginación (`offset`/`limit`) y orden; `installed` marca los instalados; los resultados son cientos: virtualizar la lista (`docs/RENDIMIENTO.md` §4) y pedir los íconos con `get_mod_icon` solo de lo que se ve (`has_icon`).
- **Bandeja "Para instalar":** `plan_mod_install` al agregar mods o elegir una receta; mostrar `entries` con su razón y `required_by` ("lo pide Iris"), `skipped` con su motivo (`ModSkipReasonDto.kind`: `not_found`, `no_compatible_version`, `missing_dependency`, `conflict`, `too_large`, `limit_exceeded`) y `download_bytes`. El botón de confirmar llama a `install_mods` con **los mismos ids**, nunca con el plan.
- **Progreso:** `operation-progress` con `stage` `resolving_mods` / `downloading_mods` y `play.stage.*` ya traducidos; el informe llega en `OperationFinishedEvent.mods` (`null` en el resto de las operaciones).
- **Lista de mods de la instancia:** `list_instance_mods`; marcar `is_present: false` ("falta el archivo": instalar de nuevo lo repara) y los externos; "Actualizar todo" con `plan_mod_updates(null)` y `update_mods(null)`.
- **Quitar:** `plan_mod_removal` antes de `remove_mods`; si `blocked` no está vacío, mostrar quiénes los necesitan y ofrecer quitarlos también (se mandan juntos); ofrecer `orphans` con `remove_orphans: true`.
- **Recetas:** `list_recipes`; instalar con `selection: { kind: "recipe", recipe_id }`. Los textos vienen en los dos idiomas: elegir según `SettingsDto.language`.
- **Errores:** `ApiError.code` con las claves `mods.*` ya traducidas en `es.json` y `en.json`; los parámetros (`mod`, `with`, `dependency`, `seconds`…) llenan el texto.

**Instancias.** El `id` son 16 dígitos hexadecimales en minúscula, creado por el núcleo; es el nombre de la carpeta (`<datos>/instances/<id>/`). El nombre es solo una etiqueta (no tiene que ser único): de 1 a 32 caracteres después de quitar espacios de los bordes, sin `\ / : * ? " < > |` ni caracteres de control, sin empezar ni terminar con `.`, y sin nombres reservados de Windows (`CON`, `PRN`, `AUX`, `NUL`, `COM1`–`COM9`, `LPT1`–`LPT9`, con o sin extensión). El cargador es `vanilla` o `fabric` (ver "Cargadores de mods").

**Cargadores de mods.** `InstanceDto.loader` es `"vanilla" | "fabric"` y `InstanceDto.loader_version` la compilación de Fabric Loader con la que la instancia juega (`"0.20.1"`), o `null` sin cargador. `NewInstanceDto.loader` pide uno; el núcleo elige la compilación, la interfaz no. Una instancia de Fabric se instala, se juega, se repara, se renombra, se duplica y se borra con los mismos comandos que una vanilla: instalar y reparar traen también el perfil de Fabric y sus librerías (reparar verifica sus hashes), y el cliente de Minecraft se comparte con la versión base. Cambiar el cargador de una instancia que ya existe no está en el contrato.

*Para la interfaz:* `list_loaders { version }` devuelve, para una versión de Minecraft, los cargadores que la soportan y la compilación estable recomendada de cada uno (`[{ loader: "fabric", recommended_version: "0.20.1" }]`; vacío si ninguno la soporta, sin error), para explicarlo antes de crear y ofrecer otra versión. `NewInstanceDto.loader` acepta además de `vanilla` y `fabric` el valor **`auto`** ("Elegí por mí"): el núcleo elige el cargador que funciona con la versión (`LoaderWish::Mods`); la instancia queda con el cargador real (`fabric`). El servicio solo se consulta a pedido, al elegir la versión con mods o al crear; nunca en segundo plano.

**Ajustes de una instancia.** `InstanceDto` trae `jvm_arguments: string[]` y `display`, una unión etiquetada por `mode`: `{ mode: "game_default" }`, `{ mode: "window", width, height }` o `{ mode: "fullscreen" }`. Cada instancia guardada antes del H5 se lee con `jvm_arguments: []` y `display: { mode: "game_default" }`. En el juego, `window` agrega `--width` y `--height` (en las versiones modernas por la característica `has_custom_resolution`, en las viejas directo) y `fullscreen` agrega `--fullscreen`. Los argumentos extra van después de los de memoria.

### Comandos de Mi PC

Detectar la PC, calificarla y recomendar o aplicar una configuración a **una** instancia (épica E10; núcleo en [`docs/ARQUITECTURA.md`](../../docs/ARQUITECTURA.md) §18). **Ningún comando usa la red** y ninguno corre solo: la lectura del hardware ocurre la primera vez que se pide y se guarda hasta que se cierra la app. Corren en un hilo para trabajo bloqueante (leer la PC lanza programas del sistema; el resto lee y escribe archivos).

| Comando | Argumentos | Resultado | Notas |
|---|---|---|---|
| `detect_hardware` | — | `HardwareReportDto` | `detected` (lo que se leyó), `corrections` (lo que el jugador corrigió; solo las partes corregidas) y `effective` (lo detectado con las correcciones encima: lo que usan las reglas). Todas las partes son opcionales: `null`, o `gpu_names: []`. Nunca falla: lo que no se pudo leer queda sin dato. |
| `correct_hardware` | `correction: HardwareDto` | `HardwareReportDto` | Guarda la corrección en `hardware.json` y devuelve el informe nuevo. Las partes que vienen puestas reemplazan a las detectadas. **Reemplaza todas las correcciones anteriores**: reenviar las que se quieren conservar; un `HardwareDto` vacío las borra. Falla con `hardware.invalid_*` si lo escrito no vale (nombre de hasta **100** caracteres, hasta **4** placas, núcleos de 1 a **1024**, memoria de **256** a **4.194.304** MB, lados de pantalla de 1 a **32768**). |
| `recommend_tuning` | `instance_id` | `TuningReportDto` | La clase de la PC (`tier`: `basic` \| `medium` \| `high`), **una línea de explicación por parte** (`factors`: placa, memoria, núcleos), una fila por ajuste (`recommendations`, siempre en este orden: `memory`, `jvm_arguments`, `render_distance`, `max_fps`, `particles`, `graphics_mode`, `performance_mods`) y `last_backup` (la copia a la que "Deshacer" volvería; `null` si no hay). No cambia nada. |
| `apply_tuning` | `instance_id`, `settings: SettingDto[]` | `TuningAppliedDto` | Aplica **solo las filas tildadas**, a esa instancia. La interfaz manda los **nombres** de las filas; el valor se vuelve a calcular en el núcleo. Antes de escribir guarda una copia fechada de `options.txt` y de `instance.json`. Devuelve `settings` (lo que se escribió; vacío si todo ya estaba como se recomienda), `backup` (la copia; `null` si no se escribió nada) y `mod_recipe`. Se rechaza con `operation.already_running` / `game.already_running` si la instancia instala o juega. |
| `undo_tuning` | `instance_id` | `TuningBackupDto` | Restaura la copia más reciente, **exacta** (si el juego todavía no había escrito `options.txt`, lo borra) y la consume: cada llamada vuelve un cambio más atrás. `tuning.nothing_to_undo` si no hay ninguna. Mismo rechazo si la instancia está ocupada. |

**Una fila (`RecommendationDto`)**: `setting`, `current` (`null` si todavía no tiene valor —el juego no escribió esa clave— o si es la fila de mods), `recommended`, `reason` (`{ key, params }`: una clave de traducción `tuning.reason.*` y los valores de sus `{marcadores}`), `is_applicable` y `is_change`. Los valores (`SettingValueDto`) son una unión etiquetada `{ kind, value }`: `megabytes`, `chunks`, `frames_per_second` (**260 = sin límite**), `particles` (`all` \| `decreased` \| `minimal`), `graphics` (`fast` \| `fancy` \| `fabulous`), `jvm_arguments` (la lista completa) y `mod_recipe` (el id de la receta).

**Lo que tiene que hacer la pantalla:**

- **Casillas:** una por fila. Mostrar tildadas las que tienen `is_change: true` y dejar sin tildar y deshabilitadas las que no (ya están como se recomienda, o `is_applicable: false`). Una fila puede no venir: si `options.txt` guarda un valor en un formato que Infernales no entiende, esa fila no aparece (para no pisarlo).
- **Nombres y valores:** `tuning.setting.<setting>` para el nombre de la fila, `tuning.value.particles.*`, `tuning.value.graphics.*` y `tuning.value.unlimited` para los valores; la explicación de cada fila es `reason.key` con `reason.params`; la de cada parte de la PC, `factors[].reason`; la clase, `tuning.class.<tier>`. Ya están en `es.json` y `en.json`.
- **Mods:** la fila `performance_mods` **no instala nada**. Si el jugador la tilda, `apply_tuning` devuelve `mod_recipe` (`"smooth-performance"`) sin tocar los mods: la pantalla sigue con `plan_mod_install { kind: "recipe", recipe_id }`, muestra el resumen "Para instalar" y solo con la confirmación llama a `install_mods` con la misma selección. La fila solo es aplicable en una instancia con cargador (`InstanceDto.loader !== "vanilla"`): en una vanilla, ofrecer crear una con Fabric.
- **Deshacer:** habilitar el botón cuando `last_backup` no es `null` (`taken_at`, segundos Unix, para mostrar la fecha); después de `apply_tuning` con `backup` distinto de `null`, o de `undo_tuning`, pedir `recommend_tuning` otra vez.
- **Corregir un dato:** mostrar `effective` con una marca en lo que está en `corrections`; guardar con `correct_hardware`, mandando todas las correcciones que se quieren conservar.
- **Nada al abrir la app:** pedir `detect_hardware` / `recommend_tuning` solo cuando se abre la pantalla (leer la PC tarda unos 80 ms en Windows).
- **Tras aplicar:** los cambios rigen desde el próximo arranque del juego; mostrar `settings` con lo que se cambió.

**Errores** (además de los generales): `hardware.invalid_name (max)`, `hardware.too_many_adapters (max)`, `hardware.invalid_cores (max)`, `hardware.invalid_memory (min, max)`, `hardware.invalid_screen (max)`, `hardware.corrupt`, `hardware.unsupported_schema (version)`, `tuning.options_unreadable` (el `options.txt` no es texto seguro de editar: no se tocó), `tuning.backup_missing` y `tuning.nothing_to_undo`. Los de instancia ocupada o inexistente son los de siempre (`operation.already_running`, `game.already_running`, `instance.not_found`) y llevan `instance_id`.

### Operaciones

- Una operación es una instalación o un "jugar". La identifica un `OperationId` (texto) que crea el núcleo y devuelve **antes** de empezar, así la interfaz puede filtrar los eventos por id.
- **Una instancia tiene como máximo una operación activa.** Otra llamada falla con `operation.already_running`. Si el juego de la instancia está abierto, `install_instance` y `play_instance` fallan con `game.already_running`.
- Instalar, reparar, jugar, **instalar mods y actualizar mods** son operaciones: todas devuelven un `OperationId`, reservan la instancia y emiten los mismos eventos. Cambiar ajustes, renombrar, duplicar y borrar reservan la instancia un momento y se niegan si está ocupada.
- Cada operación emite `operation-progress` mientras avanza y **un solo** `operation-finished` al final. Después de ese evento, la instancia queda libre.
- **Qué significa que termine `play_instance`:** emite `game-state` con `starting` y después con `running` cuando el proceso del juego existe, y enseguida `operation-finished` con `completed`. De ahí en adelante, la vida del juego se cuenta **solo** con `game-state` y `game-log`. Si algo falla antes de que el proceso exista, termina con `failed` y su error; no hay `running` ni `exited` (si falló al crear el proceso, llegó un `starting` suelto: la interfaz se guía por `operation-finished`).

### Eventos

| Evento | Carga | Cuándo |
|---|---|---|
| `infernales://operation-progress` | `OperationProgressEvent { operation_id, instance_id, stage, files_done, files_total, bytes_done, bytes_total, current }` | Como máximo unas 10 por segundo, más una en cada cambio de etapa. `stage`: `downloading_version`, `downloading_java`, `extracting_natives`, `starting`, `resolving_mods`, `downloading_mods`. Los contadores son de la etapa actual. `current` es la ruta relativa a la carpeta de datos del archivo en curso, o `null`. |
| `infernales://operation-finished` | `OperationFinishedEvent { operation_id, instance_id, outcome, error }` | Una vez por operación. `outcome`: `completed`, `cancelled` o `failed` (con `error`). `mods`: el informe de una instalación o actualización de mods (`ModInstallReportDto`: `mods`, `skipped`, `downloaded_bytes`) cuando termina `completed`; `null` en el resto. |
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
- **Mods:** `mods.invalid_id`, `mods.not_found`, `mods.source_unreachable`, `mods.source_busy (seconds)`, `mods.source_invalid_data`, `mods.list_corrupt`, `mods.list_unsupported_schema (version)`, `mods.instance_without_loader`, `mods.unknown_recipe (recipe)`, `mods.nothing_to_install`, `mods.no_compatible_version (mod)`, `mods.missing_dependency (mod, dependency)`, `mods.conflict (mod, with)`, `mods.too_large (mod)`, `mods.limit_exceeded (mod)`, `mods.removal_blocked`, `mods.nothing_to_remove`, `mods.too_many_requested (max)`, `mods.icon_unavailable`, `mods.no_icon`, `mods.unknown_project (project)`. Las descargas de mods usan los `download.*` de siempre, con `file` bajo `instances/<id>/mods-staging/`.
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
