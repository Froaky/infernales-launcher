# Registro de cambios

Todos los cambios importantes de Infernales se anotan acá.

El formato sigue [Keep a Changelog](https://keepachangelog.com/es-ES/1.1.0/) y el proyecto usa [Versionado Semántico](https://semver.org/lang/es/).

## [Sin publicar]

### Agregado

- Esqueleto del núcleo en Rust: crates `launcher-domain`, `launcher-app`, `launcher-infra` y `launcher-cli`.
- Herramientas que hacen cumplir las reglas del repositorio: `just`, `lefthook`, `cargo deny`, verificación de capas, de traducciones y de presupuestos de tamaño.
- Integración continua en GitHub Actions (Windows y Linux).
- Verificación que rechaza firmas de herramientas automáticas en commits y PR.
- Lectura del JSON de cada versión de Minecraft (formato viejo y moderno), evaluación de las reglas por sistema, arquitectura y opciones, y herencia de perfiles como los de Fabric. El JSON se verifica con el SHA-1 que publica Mojang.
- Comando `infernales-cli version <id>`: muestra la clase principal, la versión de Java, la cantidad de librerías para este sistema y el índice de recursos de una versión.
- Comando `infernales-cli install <id>`: instala todos los archivos de una versión (cliente, librerías, natives como archivos, índice y objetos de assets, configuración de logging) en la carpeta de datos, con descargas en flujo verificadas por SHA-1 y tamaño, escritura atómica, 8 descargas a la vez, reintentos con espera creciente y progreso. `--dry-run` muestra cuántos archivos y bytes bajaría sin escribir nada; `--repair` verifica el hash de todo y vuelve a bajar lo dañado; `--dir` elige la carpeta de datos.
- Las librerías sin hash publicado (por ejemplo las de Fabric) se verifican con el `.sha1` que publica su repositorio Maven; si no existe, no se instalan.

- Comando `infernales-cli play --user <nombre> --version <id>`: instala lo que falta, baja automáticamente el runtime de Java que pide la versión, prepara los natives y abre el juego con una cuenta sin conexión, mostrando su salida en vivo (Ctrl+C lo cierra). `--memory` fija la memoria máxima, `--print-command` muestra el comando sin lanzarlo (con el token oculto) y `--dry-run` muestra qué bajaría y el comando sin escribir nada.
- Soporte de las versiones 1.6 a 1.7.2 (assets `virtual`). Las anteriores a 1.6 dan un error claro en lugar de abrirse mal.
- Pantallas de la app de escritorio: biblioteca de instancias con panel de detalle, asistente de nueva instancia en tres pasos (versiones estables, snapshots y antiguas), cuenta sin conexión, jugar con progreso por etapas y cancelación, consola del juego en vivo y borrado con confirmación. Todo en español e inglés, con teclado y `prefers-reduced-motion`. Por ahora corre contra el backend simulado; el núcleo real de esos comandos todavía no está conectado.
- Instancias: cada una tiene su carpeta de juego (`instances/<id>/game`), nombre, versión, memoria y fecha de última partida, guardadas en `instance.json` con versión de formato y escritura atómica. Las dañadas o de un launcher más nuevo se muestran para poder borrarlas, sin pisarlas.
- La cuenta sin conexión elegida se recuerda en `accounts.json`, sin ningún token.
- La app de escritorio puede listar, crear y borrar instancias (borrar pide confirmar que se pierden los mundos), elegir la cuenta, instalar y jugar una instancia con progreso por etapas, cancelar, ver la salida del juego y cerrarlo. Si se cierra la ventana con el juego abierto, el juego sigue y el launcher queda sin ventana hasta que el juego termina.
- `infernales-cli play` juega la instancia que se llama como la versión (la crea la primera vez y adopta la carpeta `instances/<versión>/game` anterior, con sus mundos) y recuerda `--user` como cuenta elegida.
- La variable de entorno `INFERNALES_DATA_DIR` (ruta absoluta) reemplaza la carpeta de datos, para probar con una carpeta temporal.
- La interfaz usa sus propias fuentes (Big Shoulders Display y Schibsted Grotesk, licencia OFL, 80 KiB en total) en lugar de caer a Impact, que se veía con contorno doble.
- La consola del juego muestra las versiones viejas (como la 1.7.10) como líneas legibles (`[INFO] mensaje`) en lugar de los eventos XML de log4j crudos.
- La memoria máxima de una instancia tiene un tope de 64 GiB (65.536 MB) en lugar de 1 TiB; el asistente lo muestra en su ayuda y un valor mayor da el error traducido de siempre.
- Flujo de release (`release.yml`): con una etiqueta `v*` compila el instalador de Windows (NSIS, por usuario, de 1,8 MB) y prepara una prerelease en borrador con las sumas SHA256, el SBOM y la atestación de procedencia; la guía para comprobarlos está en `docs/VERIFICAR-RELEASE.md`. Todavía sin firma de código.
- Ajustes por instancia (núcleo): argumentos extra de la JVM (una lista validada, sin `-Xmx`/`-Xms`) y ventana del juego (tamaño o pantalla completa), que el lanzamiento aplica tanto en versiones modernas como en las viejas. `instance.json` sube a la versión 2; las instancias anteriores cargan sin perder nada.
- Memoria según el equipo: `instance_limits` informa la RAM total y la memoria recomendada (la mitad, entre 2 y 8 GB), y el tope máximo pasa a ser tres cuartos de la RAM real. Una instancia nueva sin memoria elegida usa la recomendada.
- Operaciones sobre instancias (núcleo): renombrar, duplicar con los mundos (sin seguir enlaces simbólicos), abrir la carpeta del juego o de los logs en el explorador y reparar (verifica el hash de todo, Java incluido, y baja de nuevo lo dañado).
- Ajustes del launcher (`settings.json`): idioma (`es` o `en`, por defecto el del sistema) y qué hace la ventana al abrir el juego (`keep_open`, `minimize` o `close`). Con `minimize` la ventana vuelve al cerrar el juego; con `close` se libera el WebView2 y el launcher sale cuando el juego termina.
- Log de cada partida en `instances/<id>/logs/`, rotado a los 10 últimos, de hasta 8 MiB y sin el token de la sesión ni la carpeta del usuario.
- La integración continua compila, revisa y prueba la app de escritorio en Windows, y comprueba que los tipos de TypeScript generados no se quedaron atrás de los de Rust.
- Pestaña **Ajustes**: selector de idioma (español o inglés) que se aplica al instante y se recuerda; qué hace la ventana al abrir el juego (dejarla abierta, minimizarla o cerrarla), explicado en lenguaje llano; y la lista cerrada de dominios con los que habla Infernales, con la aclaración de que no hay telemetría.
- Ajustes de cada instancia en el panel de detalle: memoria con control deslizante y campo numérico (con la recomendada para el equipo marcada y el tope según su RAM), pantalla del juego (la del juego, una ventana de un tamaño o pantalla completa) y argumentos de JVM avanzados, con los errores de validación junto al campo. El asistente de nueva instancia empieza con la memoria recomendada.
- Renombrar, duplicar (con los mundos), reparar y abrir la carpeta del juego o de los logs desde el panel de detalle. Reparar muestra el mismo progreso por etapas y se puede cancelar como "Jugar".
- La consola del juego tiene "Copiar log" (también dentro de WebView2) y "Abrir carpeta de logs".

- Fabric como cargador de una instancia (núcleo): una instancia puede jugar con Fabric y se instala, se juega, se repara, se renombra, se duplica y se borra sin ningún paso manual. El perfil y las librerías de Fabric se descargan con el mismo descargador verificado, con la misma cancelación y progreso por etapas; el cliente de Minecraft se comparte con la versión base. Al crear la instancia se elige la última compilación estable del cargador. `instance.json` sube a la versión 3 (las instancias anteriores cargan sin perder nada). Decisiones 0013 y 0014.
- `infernales-cli play --loader fabric` juega la instancia `<versión>-fabric` (la crea la primera vez); `version`, `install` y `play` entienden el id de un perfil de Fabric, y Ctrl+C cancela una instalación en curso.
- La app de escritorio acepta el cargador al crear una instancia (`create_instance` con `loader`) y muestra el de cada una (`loader` y `loader_version`); la interfaz todavía crea solo instancias sin mods.

### Pendiente

- Reducir la descarga del runtime de Java usando `lzma` cuando una librería pura en Rust pese poco: por ahora se baja sin comprimir, unas 3 veces más (decisión 0007).

### Seguridad

- Se suma `launcher.mojang.com` (dominio de Mojang) a la lista cerrada de dominios: las versiones viejas, como la 1.7.10, publican ahí su cliente y su configuración de logging. La coincidencia sigue siendo exacta, sin subdominios (decisión 0006).
- Las redirecciones HTTP se revisan en cada salto: solo se siguen hacia HTTPS y hacia un dominio de la lista cerrada, con un máximo de 5. Antes se seguían las redirecciones sin revisar el destino, así que un dominio permitido podía mandar al launcher a uno que no lo estaba.
