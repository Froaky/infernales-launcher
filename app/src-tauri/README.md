# src-tauri

Raíz de composición de la app de escritorio. Crate `infernales-app`.

- `main.rs`: construye `MojangVersionCatalog` con `default_client()` y `AllowedHosts::official()`, lo inyecta en `ListVersions` y registra los comandos.
- `commands.rs`: comandos **delgados**: convierten datos, llaman a un caso de uso y devuelven un DTO.
- `dto.rs`: las formas que ve la interfaz. De acá se generan los tipos de TypeScript (`ts-rs`).
- `error.rs`: `UiError { code, params }`. El `code` es una clave de traducción (`catalog.unreachable`), nunca texto.
- `capabilities/default.json`: permisos de la ventana. Está vacío a propósito: no hay plugins.
- `tauri.conf.json`: una sola ventana y CSP estricta (solo recursos propios; sin red desde la interfaz).

## Agregar un comando

1. DTO en `dto.rs` con `#[derive(TS)]`.
2. Comando en `commands.rs` que solo convierte y llama a un caso de uso.
3. Registrarlo en `generate_handler!` y sumar su función en `ui/src/lib/api`.
4. `cargo test -p infernales-app` regenera los tipos.

## Qué NO es

No tiene lógica de negocio, ni acceso directo a red o disco.
