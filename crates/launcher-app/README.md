# launcher-app

Los casos de uso de Infernales y los puertos (traits) que necesitan del mundo exterior. Depende solo de `launcher-domain`.

- `ports/`: lo que el núcleo pide afuera (descargas, archivos instalados, repositorio de instancias, cuenta, ajustes, logs, carpetas, proceso del juego, memoria y idioma del sistema…).
- `usecases/`: un módulo por objetivo del usuario (instalar, jugar, reparar, crear, renombrar, duplicar y borrar instancias, cambiar ajustes, abrir carpetas…).
- `activity`: a lo sumo una operación, un mantenimiento o un juego por instancia.
- `game_log`, `game_log_file`: la consola en memoria del juego y su archivo de log.
- `testing/`: falsificaciones en memoria y baterías de contrato de los puertos. Solo se compila para pruebas o con la *feature* `testing`.

Qué NO es: no sabe cómo se hace una descarga, un archivo o un proceso. Detalle en [`docs/ARQUITECTURA.md`](../../docs/ARQUITECTURA.md).
