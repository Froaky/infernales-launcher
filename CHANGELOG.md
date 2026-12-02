# Registro de cambios

Todos los cambios importantes de Infernales se anotan acá.

El formato sigue [Keep a Changelog](https://keepachangelog.com/es-ES/1.1.0/) y el proyecto usa [Versionado Semántico](https://semver.org/lang/es/).

## [Sin publicar]

### Agregado

- **Mi PC** (núcleo y comandos, historias E10-01 a E10-05 y E10-07; la pantalla es la de abajo): detecta la PC (procesador, núcleos, RAM, placas de video y, en Linux, el tipo de disco) de forma local, de solo lectura y **sin red**, y permite corregir a mano lo que se detectó mal. La califica como básica, media o alta con reglas públicas y deterministas (una tabla de familias de placas de video en el repositorio) y **explica cada parte**. Recomienda, para una instancia, la memoria, los argumentos de Java, la distancia de dibujo, el límite de cuadros, las partículas, los gráficos y los mods de rendimiento, cada fila con su valor actual, el recomendado y el motivo. Aplica **solo las filas tildadas** a **esa instancia**, después de guardar una copia exacta de `options.txt` y `instance.json`, y se puede **deshacer** (restaura la copia exacta). Los mods nunca se instalan al aplicar: se ofrece la receta y se confirma con el resumen de siempre. Conserva todo lo que el juego escribió en `options.txt` (orden, saltos de línea, marca de bytes, claves que no conoce). Decisión 0022.
- Comandos de Tauri `detect_hardware`, `correct_hardware`, `recommend_tuning`, `apply_tuning` y `undo_tuning`, con sus tipos en TypeScript y textos `tuning.*` y `hardware.*` en español e inglés.
- **Pestaña Mi PC** (épica E10, pantalla): muestra lo que Infernales leyó de tu PC (procesador, núcleos, RAM, placa de video, disco y pantalla), cada dato marcado como «Detectado» o «Corregido por vos» y editable a mano, y explica en una línea por parte por qué tu equipo es de clase básica, media o alta. Elegís una instancia y ves la tabla de ajustes recomendados (actual, recomendado y motivo); **«Configuración automática» aplica solo las filas que dejaste tildadas** y muestra qué cambió, y «Deshacer» (con confirmación) restaura el estado anterior exacto. La fila de mods de rendimiento nace sin tildar y **nunca instala nada**: te lleva a la bandeja «Para instalar» de Mods, donde instalar sigue pidiendo tu confirmación. No lee nada hasta que se abre la pestaña, se carga aparte y no suma trabajo en segundo plano. Hay un acceso directo «Optimizar para mi PC» en cada instancia de la Biblioteca y una pista en «Nueva instancia». El simulador del navegador también responde estos comandos. `node scripts/matrix-my-pc.mjs` recorre todo con la app real (lee el hardware de la PC, corrige, aplica, deshace y abre Minecraft 1.20.1 una vez con las opciones aplicadas).
- **Mods de Modrinth** (núcleo, historias E6-02, E6-03, E9-01, E9-03, E9-06): buscar mods que sirven para la versión de Minecraft y el cargador de una instancia de Fabric, ver el detalle, **planear** una instalación (el resumen "Para instalar": cada mod con su versión, tamaño, razón y quién lo pidió, con las dependencias requeridas resueltas y los conflictos informados), instalarla, ver los mods de la instancia, actualizarlos ("actualizar todo") y quitarlos (se avisa de los mods que dependen del que se quita y se ofrecen las dependencias que quedan sin uso). Cada archivo se verifica con el **SHA-512 y el tamaño** que publica Modrinth y la instalación es todo o nada y se puede cancelar sin dejar nada a medias; los `.jar` que puso el jugador se listan como "externos" y no se tocan. La interfaz solo manda ids: el núcleo resuelve todo de nuevo. Decisiones 0015 a 0019.
- **Recetas** (`recipes/`, `docs/RECETAS.md`): "Que corra más fluido", "Shaders", "Minimapa" y "Mejoras para jugar mejor", revisables por PR y embebidas en el programa. `node scripts/check-recipes.mjs` comprueba contra Modrinth que cada mod existe y tiene versiones de Fabric para las últimas versiones de Minecraft (usa la red; no corre con `just check`).
- Íconos de los mods: los baja el núcleo a pedido (solo de `cdn.modrinth.com`, hasta 512 KiB, solo PNG, JPEG, GIF o WebP, con caché en disco) y llegan a la ventana como imágenes `data:`, sin aflojar su política de contenido.
- Comandos de Tauri `search_mods`, `get_mod`, `get_mod_icon`, `list_recipes`, `plan_mod_install`, `plan_mod_updates`, `install_mods`, `update_mods`, `list_instance_mods`, `plan_mod_removal` y `remove_mods`, con sus tipos en TypeScript y errores `mods.*` traducidos.
- **Pestaña Mods** (historias E6-02, E6-03, E9-01, E9-02, E9-03, E9-05 y E9-06): se puede instalar y administrar mods desde la app, sin ningún paso manual. «¿Qué querés lograr?» ofrece las recetas; también se pueden buscar mods sueltos (con orden y páginas) y ver el detalle de cada uno. Antes de instalar nada, la bandeja **«Para instalar»** muestra cada mod con su versión y tamaño, cuáles instala porque otro los necesita («lo necesita Iris»), lo que se deja afuera y por qué, y el total; recién al confirmar se descarga, con progreso y botón para cancelar, y al terminar se ve qué quedó instalado. En «Instalados» se ve cada mod con su razón, se puede quitar (si otro lo necesita, lo dice y pide quitarlos juntos; se ofrece quitar también lo que solo ellos usaban) y «Actualizar todo». Los `.jar` que pusiste a mano se muestran como «Agregado a mano» y no se tocan.
- La biblioteca muestra el cargador («Fabric») y la cantidad de mods de cada instancia, con un acceso directo a la pestaña Mods.
- Crear una instancia **con mods**: «Con mods» se elige en la misma pantalla y Infernales escoge el cargador que funciona con la versión («Elegí por mí»); si esa versión no tiene mods, lo dice y ofrece la última estable. Al terminar abre «¿Qué querés lograr?».
- `node scripts/matrix-first-use.mjs --exe <app>` mide los clics del primer uso con una carpeta de datos vacía.
- `infernales-cli mods search|plan|install|update|list|remove|recipes` para probar todo de punta a punta.
- Duplicar una instancia copia también la lista de mods que instaló Infernales (`mods.json`).
- Todas las consultas a servicios llevan un `User-Agent` que nombra el programa y su repositorio público (`infernales-launcher/<versión> (github.com/Froaky/infernales-launcher)`), como pide Modrinth, sin datos personales.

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
- Fabric como cargador de una instancia (núcleo): una instancia puede jugar con Fabric y se instala, se juega, se repara, se renombra, se duplica y se borra sin ningún paso manual. El perfil y las librerías de Fabric se descargan con el mismo descargador verificado, con la misma cancelación y progreso por etapas; el cliente de Minecraft se comparte con la versión base. Al crear la instancia se elige la última compilación estable del cargador. `instance.json` sube a la versión 3 (las instancias anteriores cargan sin perder nada). Decisiones 0013 y 0014.
- `infernales-cli play --loader fabric` juega la instancia `<versión>-fabric` (la crea la primera vez); `version`, `install` y `play` entienden el id de un perfil de Fabric, y Ctrl+C cancela una instalación en curso.
- La app de escritorio acepta el cargador al crear una instancia (`create_instance` con `loader`) y muestra el de cada una (`loader` y `loader_version`); la interfaz todavía crea solo instancias sin mods.

### Corregido

- **1.16.5 con la cuenta sin conexión: «Multiplayer» y «Minecraft Realms» salían en gris.** El juego le pregunta a un servicio de Mojang qué puede hacer la cuenta, y la `authlib` de esa versión toma la respuesta de error (401) como «nada está permitido». Ahora, para las versiones con esa `authlib`, el juego recibe cuatro propiedades que apuntan ese servicio a un puerto cerrado de la propia máquina: cae al camino «sin conexión» y el botón queda habilitado. El launcher no hace ninguna conexión nueva y el juego deja de mandar el token `0` a Mojang. Decisión 0021. Las demás versiones de la matriz (1.8.9, 1.12.2, 1.18.2, 1.19.4, 1.20.1, 1.20.6, 1.21.1 y 26.3) ya tenían el botón habilitado.
- El error de memoria por debajo del mínimo decía «entre 512 y 65536 MB» aunque el equipo permitiera menos: ahora muestra el tope real del equipo.
- `scripts/matrix-versions.mjs --multiplayer` comprueba el botón «Multiplayer» y el intento de conectarse a `localhost` en cada versión (ver `docs/PRUEBAS-MANUALES.md`).

### Cambiado

- **Primer uso en dos clics** (decisión 0020): «Nueva instancia» es una sola pantalla en lugar de tres pasos, con todo ya elegido (la primera versión estable, «Mi mundo», la memoria recomendada dentro de «Avanzado»). Al abrir Infernales por primera vez alcanza con «Crear instancia», escribir tu nombre de jugador y «Crear y jugar»: antes eran 6 clics. Los errores del nombre de jugador y de la memoria salen en esa misma pantalla.

- Todos los mensajes de error de la red, los archivos y el juego dicen ahora qué hacer (reintentar, elegir otra versión, usar «Reparar» o actualizar Infernales), en español y en inglés; una prueba lo exige.
- Un nombre de jugador con espacios ya no dice «(no )» con un carácter invisible: dice que no puede tener espacios y qué usar en su lugar.
- La memoria de una instancia nueva que no es un número («mucha», «8 GB», «2,5») ya no se cambia en silencio por la recomendada: el asistente avisa que tiene que estar entre el mínimo y el máximo.
- En el asistente, el error de una memoria mayor a la que tiene el equipo aparece junto al campo de memoria, no suelto debajo.
- Abrir un segundo juego de una versión que ya está abierta (por ejemplo en otra instancia) ya no deja a medio borrar la carpeta de natives del primero ni muestra «revisá el espacio libre»: una carpeta de natives completa se deja como está.

### Pendiente

- Reducir la descarga del runtime de Java usando `lzma` cuando una librería pura en Rust pese poco: por ahora se baja sin comprimir, unas 3 veces más (decisión 0007).

## [0.5.0] - 2026-12-01

Primera versión pública (prerelease). El instalador de Windows todavía no está firmado: Windows avisa de un "editor desconocido". La guía para comprobar que es el original está en `docs/VERIFICAR-RELEASE.md`.

### Agregado

- **Aplicación de escritorio para Windows 10 y 11 (64 bits)**, en español e inglés, con teclado y respeto de la opción de reducir animaciones del sistema.
- **Instancias**: cada una es una copia del juego con su propia carpeta, sus mundos y su configuración, sin mezclarse con las demás. Crear, renombrar, duplicar (con los mundos) y borrar (pide confirmar que se pierden los mundos).
- **Versiones de Minecraft Java desde la 1.6**, estables, snapshots y antiguas. Las anteriores a la 1.6 todavía no se pueden abrir y muestran un error claro.
- **Jugar con una cuenta sin conexión**: elegís un nombre y Infernales se acuerda de él. No sirve para entrar a servidores premium. El inicio de sesión con Microsoft todavía no está.
- Infernales **baja lo que hace falta del sitio oficial de Mojang**, comprueba cada archivo antes de usarlo e instala solo el Java que pide cada versión. Se puede cancelar y muestra el progreso por etapas.
- **Consola del juego** en vivo, con "Copiar log" y "Abrir carpeta de logs". Cada partida guarda su registro en la carpeta de la instancia (los últimos 10), sin tu sesión ni el nombre de tu carpeta de usuario.
- **Reparar una instancia**: revisa todos los archivos y baja de nuevo solo lo dañado, sin tocar tus mundos ni tus opciones.
- **Ajustes de cada instancia**: memoria (con la recomendada para tu equipo marcada y un tope según tu RAM), pantalla del juego (la del juego, ventana de un tamaño o pantalla completa) y argumentos avanzados de Java.
- **Ajustes de Infernales**: idioma (español o inglés, se aplica al instante) y qué hace la ventana cuando se abre el juego (dejarla abierta, minimizarla o cerrarla para ahorrar memoria).
- Pestaña **Ajustes** con la lista cerrada de sitios con los que habla Infernales, la aclaración de que no hay telemetría y un apartado "Acerca de" con la versión, la licencia y la dirección del código.
- Si cerrás la ventana con el juego abierto, el juego sigue.
- Tipografías propias, para que el texto se vea igual en todas las PC.

### Seguridad

- Infernales solo se conecta a una lista cerrada de sitios (Mojang, y Fabric y Modrinth para lo que viene más adelante). Cualquier otro se bloquea, también cuando un sitio permitido intenta redirigir a uno que no lo está.
- Todo archivo descargado se verifica por hash antes de usarse.
- Sin telemetría ni publicidad.
- El instalador se genera en GitHub Actions desde el código publicado y trae sumas SHA256, la lista de dependencias (SBOM) y una atestación de procedencia.
- El instalador instala solo para tu usuario, sin pedir permisos de administrador, y se desinstala desde *Aplicaciones instaladas* sin borrar tus mundos.
