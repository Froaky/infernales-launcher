# launcher-app

Los casos de uso de Infernales y los puertos (traits) que necesitan del mundo exterior. Depende solo de `launcher-domain`.

- `ports/`: lo que el núcleo pide afuera (descargas, archivos instalados, repositorio de instancias, cuenta, ajustes, logs, carpetas, proceso del juego, el servicio de un cargador de mods (`ModLoaderInstaller`), la fuente de mods (`ModSource`), la lista y la carpeta de mods de una instancia, los íconos y las recetas, memoria y idioma del sistema, lectura del hardware, correcciones del jugador, `options.txt` y copias previas a un cambio de configuración…).
- `usecases/`: un módulo por objetivo del usuario (instalar, jugar, reparar, elegir el cargador de mods, crear, renombrar, duplicar y borrar instancias, cambiar ajustes, abrir carpetas…). `usecases/tuning/`: detectar la PC, corregir lo detectado, recomendar una configuración para una instancia, aplicar solo las filas tildadas (con copia antes) y deshacer; nunca instala mods. `usecases/mods/`: buscar, planear, instalar, actualizar, listar y quitar mods, y los íconos.
- `loader_profiles`: una fuente de versiones que también conoce los perfiles de un cargador de mods (Fabric), para que instalar y jugar no sepan qué cargadores existen.
- `activity`: a lo sumo una operación, un mantenimiento o un juego por instancia.
- `game_log`, `game_log_file`: la consola en memoria del juego y su archivo de log.
- `testing/`: falsificaciones en memoria y baterías de contrato de los puertos. Solo se compila para pruebas o con la *feature* `testing`.

Qué NO es: no sabe cómo se hace una descarga, un archivo o un proceso. Detalle en [`docs/ARQUITECTURA.md`](../../docs/ARQUITECTURA.md).
