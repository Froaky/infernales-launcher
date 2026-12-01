# Registro de cambios

Todos los cambios importantes de Infernales se anotan acá.

El formato sigue [Keep a Changelog](https://keepachangelog.com/es-ES/1.1.0/) y el proyecto usa [Versionado Semántico](https://semver.org/lang/es/).

## [Sin publicar]

### Agregado

- Fabric como cargador de una instancia (núcleo): una instancia puede jugar con Fabric y se instala, se juega, se repara, se renombra, se duplica y se borra sin ningún paso manual. El perfil y las librerías de Fabric se descargan con el mismo descargador verificado, con la misma cancelación y progreso por etapas; el cliente de Minecraft se comparte con la versión base. Al crear la instancia se elige la última compilación estable del cargador. `instance.json` sube a la versión 3 (las instancias anteriores cargan sin perder nada). Decisiones 0013 y 0014.
- `infernales-cli play --loader fabric` juega la instancia `<versión>-fabric` (la crea la primera vez); `version`, `install` y `play` entienden el id de un perfil de Fabric, y Ctrl+C cancela una instalación en curso.
- La app de escritorio acepta el cargador al crear una instancia (`create_instance` con `loader`) y muestra el de cada una (`loader` y `loader_version`); la interfaz todavía crea solo instancias sin mods.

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
