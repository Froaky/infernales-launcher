# features/settings

La pestaña "Ajustes" del launcher: idioma, qué hace la ventana al abrir el juego y la lista de dominios con los que habla Infernales.

- `settings.store.svelte.ts`: lee `getSettings` al arrancar y guarda con `updateSettings`. El idioma se aplica **antes** de guardar (cambia al instante); si guardar falla, vuelve al idioma guardado y muestra el error traducido.
- `network-domains.ts`: la **única** lista de dominios de la interfaz, agrupada por servicio. `network-domains.test.ts` la compara con `AllowedHosts::official()` (Rust) y con la sección 5 de `docs/FIRMA-DE-CODIGO.md`: si una cambia sin las otras, falla.
- `components/`: `SettingsView` (idioma y "Al abrir el juego") y `NetworkPanel` (red y datos). Solo presentan.

Qué NO es: no minimiza ni cierra la ventana (lo hace el núcleo al abrir el juego, ver `app/src-tauri/README.md`) y no traduce (el idioma lo aplica `lib/i18n`).
