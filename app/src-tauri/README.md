# src-tauri

Raíz de composición de la app de escritorio. Crate `infernales-app`.

- `main.rs`: arma los adaptadores reales, los inyecta en los casos de uso y registra los comandos.
- `commands.rs` y `commands/`: comandos **delgados**: convierten datos, llaman a un caso de uso y devuelven un DTO.
- `dto.rs` y `dto/`: las formas que ve la interfaz. De acá se generan los tipos de TypeScript (`ts-rs`) en `ui/src/lib/api/generated/`.
- `error.rs`: `UiError { code, params }`. El `code` es una clave de traducción (`catalog.unreachable`), nunca texto.
- `capabilities/default.json`: permisos de la ventana: solo escuchar y dejar de escuchar eventos (`core:event:allow-listen` y `allow-unlisten`). No hay plugins.
- `tauri.conf.json`: una sola ventana y CSP estricta (solo recursos propios; sin red desde la interfaz).

## Contrato con la interfaz

La interfaz lo consume **solo** a través de `ui/src/lib/api/` (`index.ts`), que tipa cada comando y evento (`contract.ts`). Los nombres de los argumentos son `snake_case`, igual que los campos de los DTO.

### Comandos

Todos devuelven el resultado o fallan con un `UiError`.

| Comando | Argumentos | Resultado | Notas |
|---|---|---|---|
| `list_versions` | `kinds: VersionKindDto[] \| null` | `VersionDto[]` | Solo `release` si `kinds` es `null`. |
| `instance_limits` | — | `InstanceLimitsDto` | Memoria por defecto **2048 MB**, mínima **512**, máxima **65536** (64 GiB, un tope fijo porque el dominio no conoce la RAM del equipo; constantes de `launcher_domain::launch::Memory`); nombre de hasta **32** caracteres. |
| `list_instances` | — | `InstanceEntryDto[]` | Unión etiquetada: `{ status: "ok", instance }` o `{ status: "broken", id, error }` (archivo dañado, ausente o de un esquema más nuevo). **Orden:** las jugadas primero, por última vez jugada descendente; después las nunca jugadas, por creación descendente; al final las dañadas. |
| `create_instance` | `request: NewInstanceDto` | `InstanceDto` | `memory_mb: null` usa 2048. No descarga nada. |
| `delete_instance` | `instance_id`, `confirm_deleting_worlds: bool` | `null` | **Borra los mundos.** Sin `true` falla con `instance.confirmation_required`. Funciona también con instancias dañadas. Se rechaza si la instancia tiene una operación o un juego activo. |
| `get_account` | — | `AccountDto \| null` | `null` hasta que se elige un nombre. |
| `set_account` | `name` | `AccountDto` | Cuenta sin conexión; el UUID se deriva del nombre. No hay tokens. |
| `install_instance` | `instance_id` | `OperationId` | Vuelve enseguida. Instala versión, Java y natives. Falla en el acto con `instance.not_found`, `instance.corrupt`, `operation.already_running` o `game.already_running`. |
| `play_instance` | `instance_id` | `OperationId` | Vuelve enseguida. Instala lo que falta y abre el juego. Falla en el acto por los mismos motivos que `install_instance`; sin cuenta elegida, la operación empieza y termina `failed` con `account.missing` antes de cualquier etapa. |
| `cancel_operation` | `operation_id` | `null` | Pide que pare; la operación termina con `cancelled`. |
| `stop_game` | `instance_id` | `null` | Termina el juego; llega `game-state` con `exited`. |
| `get_game_log` | `instance_id` | `LogLineDto[]` | Las últimas 5000 líneas del juego de esa instancia en esta sesión, la más vieja primero. |

**Instancias.** El `id` son 16 dígitos hexadecimales en minúscula, creado por el núcleo; es el nombre de la carpeta (`<datos>/instances/<id>/`). El nombre es solo una etiqueta (no tiene que ser único): de 1 a 32 caracteres después de quitar espacios de los bordes, sin `\ / : * ? " < > |` ni caracteres de control, sin empezar ni terminar con `.`, y sin nombres reservados de Windows (`CON`, `PRN`, `AUX`, `NUL`, `COM1`–`COM9`, `LPT1`–`LPT9`, con o sin extensión). El cargador es `vanilla` por ahora.

### Operaciones

- Una operación es una instalación o un "jugar". La identifica un `OperationId` (texto) que crea el núcleo y devuelve **antes** de empezar, así la interfaz puede filtrar los eventos por id.
- **Una instancia tiene como máximo una operación activa.** Otra llamada falla con `operation.already_running`. Si el juego de la instancia está abierto, `install_instance` y `play_instance` fallan con `game.already_running`.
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
- **Catálogo y versiones:** `catalog.unreachable`, `catalog.invalid_data`, `catalog.host_not_allowed (host)`, `version.invalid_id`, `version.not_found (id)`, `version.unreachable`, `version.hash_mismatch`, `version.invalid_data`, `version.invalid_inheritance`.
- **Descargas** (todas con `file`, relativo a la carpeta de datos): `download.invalid_url`, `download.redirect_refused`, `download.not_found`, `download.rejected (status)`, `download.server_error (status)`, `download.rate_limited`, `download.interrupted`, `download.hash_mismatch`, `download.size_mismatch`, `download.checksum_unavailable`.
- **Recursos, Java y natives:** `assets.unreachable`, `assets.hash_mismatch`, `assets.invalid_data`, `runtime.not_published (component)`, `runtime.unreachable`, `runtime.hash_mismatch`, `runtime.invalid_data`, `natives.invalid_archive (archive)`.
- **Lanzamiento y proceso:** `launch.missing_variable (name)`, `launch.unsupported_version`, `launch.unsafe_name (name)`, `process.java_missing`, `process.java_not_executable`, `process.start_failed`, `process.io`.
- **Instancias:** `instance.name_empty`, `instance.name_too_long (max)`, `instance.name_invalid_character (character)`, `instance.name_reserved`, `instance.invalid_memory (min, max)`, `instance.not_found`, `instance.corrupt`, `instance.unsupported_schema (version)`, `instance.confirmation_required`.
- **Cuenta:** `account.name_length (min, max)`, `account.name_invalid_character (character)`, `account.corrupt`, `account.unsupported_schema (version)`, `account.missing` (jugar sin haber elegido nombre).
- **Operaciones y juego:** `operation.already_running (instance_id)`, `operation.not_found`, `operation.cancelled`, `game.already_running (instance_id)`, `game.not_running`.

## Cerrar la ventana

- Si no hay ningún juego abierto, cerrar la ventana cierra la app. Una instalación en curso se cancela.
- **Si hay un juego abierto, el juego sigue.** La ventana se destruye (se libera el WebView2, que es lo que más memoria usa) y el proceso del launcher queda **sin ventana y sin ícono de bandeja** hasta que el juego cierra; en ese momento termina. Las operaciones en curso se cancelan igual.

## Carpeta de datos

Por defecto, la del sistema (`%APPDATA%\Infernales` en Windows). La variable de entorno **`INFERNALES_DATA_DIR`** la reemplaza por otra (ruta absoluta); sirve para probar la app de punta a punta con una carpeta temporal sin tocar la real.

## Límites conocidos

- Abrir la app dos veces no comparte el estado entre los dos procesos: cada uno cree que no hay operaciones ni juegos activos. Una sola instancia de la app queda para más adelante.

## Agregar un comando

1. DTO en `dto/` con `#[derive(TS)]`.
2. Comando en `commands/` que solo convierte y llama a un caso de uso.
3. Registrarlo en `generate_handler!`, sumarlo a `Commands` en `ui/src/lib/api/contract.ts`, a su función en `index.ts` y al backend simulado (`ui/src/lib/api/mock/`).
4. `cargo test -p infernales-app` regenera los tipos.

## Qué NO es

No tiene lógica de negocio, ni acceso directo a red o disco.
