# launcher-infra

Los adaptadores que implementan los puertos de `launcher-app`: la única capa que toca la red, el disco o el sistema operativo.

- Red: transporte HTTP con lista cerrada de dominios, descargas en flujo verificadas por hash, Mojang (`mojang/`) y los cargadores de mods (`loaders/`, hoy Fabric).
- Disco: instancias, cuenta y ajustes en JSON con escritura atómica y migraciones (`instance_store`, `account_store`, `settings_store`, `versioned_json`), archivos instalados, natives, logs por partida, copia de la carpeta de juego (`files`, `natives`, `game_logs`, `game_folder_copier`).
- Sistema: carpeta de datos, proceso del juego, explorador de archivos, memoria y idioma del sistema (`app_paths`, `process`, `folder_opener`, `system_memory`, `system_locale`).

Qué NO es: no tiene reglas de negocio. Las pruebas de integración usan un servidor falso y carpetas temporales. Detalle en [`docs/ARQUITECTURA.md`](../../docs/ARQUITECTURA.md).
