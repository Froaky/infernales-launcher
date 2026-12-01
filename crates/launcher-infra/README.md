# launcher-infra

Los adaptadores que implementan los puertos de `launcher-app`: la única capa que toca la red, el disco o el sistema operativo.

- Red: transporte HTTP con lista cerrada de dominios, descargas en flujo verificadas por hash, Mojang (`mojang/`), los cargadores de mods (`loaders/`, hoy Fabric) y Modrinth (`modrinth/`, con caché de un minuto y espera ante `429`).
- Disco: instancias, cuenta y ajustes en JSON con escritura atómica y migraciones (`instance_store`, `account_store`, `settings_store`, `versioned_json`), archivos instalados, natives, logs por partida, copia de la carpeta de juego (`files`, `natives`, `game_logs`, `game_folder_copier`).
- Mods: `mods_store` (`mods.json`), `mod_files` (la carpeta de mods y la de paso), `mod_icons` (caché de íconos) y `recipes` (los JSON de `recipes/` embebidos). Las pruebas de `modrinth/` usan respuestas reales (`tests/fixtures/modrinth/`); `tests/live_mods.rs` (ignorada, usa la red) instala y cancela de verdad.
- Mi PC: `hardware_probe` (lee el equipo con programas del sistema por ruta absoluta, **sin red** y sin dependencias; Linux y macOS sin probar en máquinas reales), `hardware_store` (`hardware.json`), `game_options` (edita `options.txt` conservando todo lo demás, con BOM y CRLF) y `tuning_backups` (copias exactas antes de cambiar). Pruebas con salidas guardadas en `tests/fixtures/{hardware,options}/`.
- Sistema: carpeta de datos, proceso del juego, explorador de archivos, memoria y idioma del sistema (`app_paths`, `process`, `folder_opener`, `system_memory`, `system_locale`).

Qué NO es: no tiene reglas de negocio. Las pruebas de integración usan un servidor falso y carpetas temporales. Detalle en [`docs/ARQUITECTURA.md`](../../docs/ARQUITECTURA.md).
