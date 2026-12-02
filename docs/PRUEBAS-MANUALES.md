# Pruebas manuales con la app instalada

Lo que las pruebas automáticas no cubren: que las versiones de Minecraft que la gente juega **arranquen de verdad** con la app instalada. Son scripts de Node que manejan la interfaz real por el protocolo de depuración de WebView2 (`WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS=--remote-debugging-port=…`), como lo haría una persona: crean la instancia con el asistente, pulsan «Jugar», esperan la ventana del juego y el menú principal, pulsan «Cerrar el juego» y miden.

**No entran en `just check` ni en la CI**: abren ventanas y bajan gigas. Hay que correrlos a mano antes de publicar una versión.

## Cómo correrlos

Con el instalador de la última release instalado (`/S`, ver [`VERIFICAR-RELEASE.md`](VERIFICAR-RELEASE.md)) o con un binario de producción (`npm run tauri -- build --no-bundle` en `app/`, queda en `target/release/infernales-app.exe`):

```powershell
node scripts/matrix-versions.mjs --exe "$env:LOCALAPPDATA\Infernales\infernales-app.exe"
node scripts/matrix-hard-cases.mjs --exe "$env:LOCALAPPDATA\Infernales\infernales-app.exe"
node scripts/matrix-first-use.mjs --exe "$env:LOCALAPPDATA\Infernales\infernales-app.exe"
node scripts/matrix-mods.mjs --exe "$env:LOCALAPPDATA\Infernales\infernales-app.exe"
node scripts/matrix-my-pc.mjs --exe "$env:LOCALAPPDATA\Infernales\infernales-app.exe" --screenshots docs/evidencia/mi-pc
```

Un binario hecho con `cargo build --release` a secas **no sirve**: sin la *feature* `custom-protocol` que activa `tauri build`, la ventana apunta al servidor de desarrollo (`localhost:1420`) y queda en «no se puede acceder a esta página».

- `--versions 1.8.9,1.20.1,latest` elige las versiones (`latest` es la última estable); `--port` fija el puerto de depuración (por defecto uno libre); `--screenshots <carpeta>` guarda una captura de la ventana de cada juego (solo de esa ventana, con `PrintWindow`); `--json <archivo>` guarda los resultados; `--help` lista el resto.
- `--multiplayer` agrega la parte de multijugador (ver abajo).
- `--cases path,cancel,repair,memory,names,close-window,two-legacy,two-modern` elige los casos difíciles.
- Cada corrida usa una **carpeta de datos nueva** (`INFERNALES_DATA_DIR`) y la borra al terminar: nunca toca `%APPDATA%\Infernales`. Solo termina procesos `java.exe` que viven dentro de esa carpeta.
- Hacen falta unos 3 GB libres para la matriz completa y Node 22 o más nuevo. Una versión a la vez; el código de salida es 0 solo si todas pasan.

Qué comprueba cada versión: (a) la instalación termina sin errores, (b) aparece la ventana `Minecraft <versión>`, (c) el log de la partida muestra que cargó los sonidos y los recursos (`OpenAL initialized` o `Sound engine started`) sin errores fatales, y sigue vivo 10 s, (d) «Cerrar el juego» lo termina, no queda `java.exe` y la pantalla vuelve a «Jugar», (e) el log quedó en `instances/<id>/logs/`.

## Resultado de la matriz (2026-12-01)

App: instalador de la corrida verde `46671497299` de `release.yml` (commit `10503d0`, versión 0.1.0), con SHA256 y atestación de procedencia verificados e instalado con `/S`. Windows 11, 32 GB de RAM, memoria por instancia la recomendada (8 GB), conexión doméstica. Las versiones se jugaron **en este orden**, en una sola carpeta de datos, así que de la segunda en adelante parte de lo que necesitan ya estaba (columna «Compartido»). Cada una abrió la ventana, llegó al menú principal y se cerró desde el launcher (capturas revisadas a ojo).

| Versión | Java (runtime) | Instalación | Hasta la ventana | Hasta el menú | Descargado | En disco (nuevo) | Resultado |
|---|---|---|---|---|---|---|---|
| 1.8.9 | `jre-legacy` (1.8.0_51) | 24 s | 28 s | 28 s | 282 MB | 306 MB | OK |
| 1.12.2 | `jre-legacy` (1.8.0_51) | 12 s | 16 s | 16 s | 65 MB | 67 MB | OK |
| 1.16.5 | `jre-legacy` (1.8.0_51) | 33 s | 47 s | 53 s | 268 MB | 274 MB | OK |
| 1.18.2 | `java-runtime-beta` (17.0.21) | 26 s | 41 s | 49 s | 345 MB | 351 MB | OK |
| 1.19.4 | `java-runtime-gamma` (17.0.21) | 26 s | 35 s | 39 s | 350 MB | 350 MB | OK |
| 1.20.1 | `java-runtime-gamma` (17.0.21) | 7 s | 16 s | 18 s | 83 MB | 86 MB | OK |
| 1.20.6 | `java-runtime-delta` (21.0.13) | 17 s | 27 s | 35 s | 193 MB | 197 MB | OK |
| 1.21.1 | `java-runtime-delta` (21.0.13) | 12 s | 21 s | 23 s | 192 MB | 196 MB | OK |
| 26.3 (última estable) | `java-runtime-epsilon` (25.0.5) | 1 min 14 s | 1 min 34 s | 1 min 38 s | 590 MB | 607 MB | OK |

Todas se cerraron con «Cerrar el juego» (mensaje «Cerraste el juego», sin `java.exe` suelto, log en `instances/<id>/logs/`). Sin mundos: no se entró a ninguno. Para una versión sola desde cero: 1.20.1 bajó 793 MB y tardó 1 min 27 s en instalar (1 min 45 s hasta la ventana).

**Lo que se comparte.** Peso de cada versión **sola** (`infernales-cli install --dry-run` en una carpeta vacía, sin Java) frente a lo que bajó de verdad en el orden de arriba:

| Versión | Sola | Bajó de verdad | Compartido con las anteriores |
|---|---|---|---|
| 1.8.9 | 139 MB | 139 MB | 0 % |
| 1.12.2 | 173 MB | 65 MB | 62 % |
| 1.16.5 | 383 MB | 268 MB | 30 % |
| 1.18.2 | 524 MB | 257 MB | 51 % |
| 1.19.4 | 650 MB | 261 MB | 60 % |
| 1.20.1 | 705 MB | 83 MB | 88 % |
| 1.20.6 | 720 MB | 97 MB | 86 % |
| 1.21.1 | 880 MB | 192 MB | 78 % |
| 26.3 | 589 MB | 488 MB | 17 % |

Las nueve juntas ocupan **2,4 GB** (librerías 349 MB, recursos 1,3 GB, clientes 255 MB, cinco runtimes de Java 517 MB), contra unos 5,5 GB si cada una viviera sola con su Java. El runtime de Java se baja una sola vez por componente.

## Multijugador con la cuenta sin conexión (2026-12-01)

La razón de ser de Infernales es jugar sin cuenta premium, así que «Multiplayer» tiene que estar habilitado y poder conectarse a servidores en modo sin verificación. `--multiplayer` agrega a cada versión de la matriz:

1. **Abrir «Multiplayer» > «Direct Connection» y unirse a `localhost`**, donde no escucha nada: lo esperado es «Failed to connect to the server» con la conexión rechazada y, en el log, `Couldn't connect to server`. Es la prueba que cuenta: si el juego intentó conectarse, el botón estaba habilitado (uno apagado ignora el clic y no se abre ninguna pantalla). Los clics van como mensajes de ventana al juego, sin usar el cursor ni el teclado de la persona. Como «Crear y jugar» arranca el juego antes de poder escribir nada en su carpeta, la matriz cierra ese primer juego, escribe las opciones y vuelve a pulsar «Jugar» (también prueba jugar una instancia que ya existe). La carpeta temporal lleva un `options.txt` con `lastServer:localhost` (la dirección ya escrita: teclear en la ventana no es fiable entre las bibliotecas de entrada de la matriz), `onboardAccessibility:false` (sin la pantalla de bienvenida de 1.19.4 en adelante) y `skipMultiplayerWarning:true` (sin el aviso de multijugador de las versiones nuevas).
2. **Mirar el color del botón** del menú principal frente al de «Singleplayer» (un botón apagado se dibuja mucho más oscuro). Solo sirve con la pantalla a la vista: con la sesión bloqueada Windows dibuja todas las ventanas en blanco o negro, y entonces la lectura se descarta (nunca cuenta como «habilitado»). La ventana se trae al frente antes de mirarla (`PrintWindow` solo ve bien una ventana que no está tapada).

No se conecta a ningún servidor ajeno ni se acepta ningún término. `--reuse-downloads <carpeta>` copia el `shared/` de una corrida anterior para no bajar todo otra vez (solo para repetir comprobaciones: los tiempos de instalación dejan de servir).

Resultado con la app de producción de esta rama (`tauri build --no-bundle`), carpeta de datos nueva, cuenta `Matriz_Prueba`, Windows 11:

| Versión | `authlib` | Antes del arreglo | Después del arreglo |
|---|---|---|---|
| 1.8.9 | 1.5.21 | habilitado | habilitado, `localhost` rechazado |
| 1.12.2 | 1.5.25 | habilitado | habilitado, `localhost` rechazado |
| **1.16.5** | **2.1.28** | **EN GRIS** (también «Minecraft Realms») | **habilitado, `localhost` rechazado** |
| 1.18.2 | 3.3.39 | habilitado | habilitado, `localhost` rechazado |
| 1.19.4 | 3.18.38 | habilitado | habilitado, `localhost` rechazado |
| 1.20.1 | 4.0.43 | habilitado | habilitado, `localhost` rechazado |
| 1.20.6 | 6.0.54 | habilitado | habilitado, `localhost` rechazado |
| 1.21.1 | 6.0.54 | habilitado | habilitado, `localhost` rechazado |
| 26.3 | 10.0.77 | habilitado | habilitado, `localhost` rechazado |

«Antes» se midió con el mismo comando sin las propiedades nuevas, mirando una captura de cada ventana (1.16.5: botón de brillo 43,6 contra 110,8 de «Singleplayer»; las demás, iguales). «Después» son dos corridas completas de la matriz: la segunda dio 9 de 9; en la primera 1.12.2 falló en «Cerrar el juego» (el botón del launcher no estaba habilitado), sin relación con el multijugador, y no se repitió. Contraste: con 1.16.5 sin las propiedades, el mismo recorrido de clics no produce ningún intento de conexión.

**Causa** (completa en la decisión [0021](decisiones/0021-multijugador-de-la-cuenta-sin-conexion-en-1-16.md)): en 1.16.5 el botón depende de `Minecraft.s()` = `serversAllowed()` del servicio social de `authlib 2.1.28`, que pide `GET api.minecraftservices.com/privileges`. Con el token `0` el servicio contesta **401 con el cuerpo `{"path":"/privileges"}`**, sin campo `error`, y esa `authlib` lo toma por una respuesta válida con todos los privilegios apagados. Las otras versiones tratan el 401 como fallo y caen al modo sin conexión (el log de 1.19.4 muestra `status=401 … /player/attributes`). El arreglo apunta el servicio de permisos de esa `authlib` a un puerto cerrado de la propia máquina; el juego deja de mandar el token `0` a Mojang y el launcher no hace ninguna conexión nueva.

La lista de servidores de las versiones nuevas (revisada en 1.21.1) no avisa nada por la cuenta sin conexión.

## Primer uso

Carpeta de datos vacía, app recién abierta, última estable (26.3), manejando la pantalla como una persona (`node scripts/matrix-first-use.mjs --exe <app>`; escribir el nombre no cuenta como clic). El plan pide menos de 3.

| | Clics | Recorrido |
|---|---|---|
| **Antes** (0.1.0, asistente de tres pasos) | **6** | «Crear instancia» · «Siguiente» (¿Qué querés jugar?) · «Siguiente» (versión) · «Crear instancia» (nombre y memoria) · «Jugar» · «Guardar» (nombre de jugador) |
| **Ahora** (decisión [`0020`](decisiones/0020-primer-uso-en-dos-clics.md), binario de producción de la rama `feat/h6-ui`) | **2** | «Crear instancia» · escribir el nombre de jugador · «Crear y jugar» |

Medido con el binario de producción: el script termina cuando llega `game-state: running` (el proceso del juego existe) y cuenta **2 clics**. Con «Con mods» elegido en la misma pantalla son 3 («Crear instancia», «Con mods», «Crear y elegir mods») y la persona queda en «¿Qué querés lograr?».

Los mensajes de error de ese camino (versiones, descargas, Java, natives, proceso, disco, nombre, memoria) existen en español y en inglés (`check-i18n` lo exige) y ahora todos dicen qué hacer (una prueba de la interfaz lo exige). Los de nombre de jugador y memoria salen en la misma pantalla, junto a su campo.

## Recorrido de mods (2026-12-01)

`node scripts/matrix-mods.mjs --exe <app> [--screenshots <carpeta>]`: la app real, **Modrinth de verdad** y el juego, en una carpeta de datos nueva que se borra al terminar. Maneja la interfaz como una persona (sin atajos al núcleo, salvo el aviso del mod sin versión, ver abajo). Binario de producción de `feat/h6-ui`, Windows 11, conexión doméstica.

| Paso | Resultado |
|---|---|
| Crear una instancia **Fabric 1.20.1** con el asistente («Con mods», «Elegí por mí») | OK: Fabric Loader 0.20.1, la pestaña Mods se abre en «¿Qué querés lograr?» (5 clics con el cambio de versión) |
| **Iris solo** desde la búsqueda y la bandeja | OK: el resumen muestra Iris 1.7.6+1.20.1 (2,6 MB) y **Sodium como dependencia** («lo necesita Iris Shaders», versión beta marcada); se instalaron los 2 |
| Quitar Sodium con Iris instalado | OK: bloqueado, dice quién lo necesita y ofrece quitarlos juntos; sin botón de quitarlo solo |
| Receta «Que corra más fluido» | OK: 6 mods en el resumen (Sodium se actualiza, Lithium, FerriteCore, ImmediatelyFast, Entity Culling y Fabric API como dependencia de Entity Culling), 5,5 MB |
| **Cancelar** una instalación a mitad (receta «Mejoras para jugar mejor») | OK: el estado pasa a «cancelado», **ningún jar nuevo** en la carpeta de mods y nada en `mods-staging`; al instalar de nuevo, los 5 mods quedan instalados |
| Un mod sin versión para 1.20.1 | OK: el núcleo lo informa como aviso (`no_compatible_version`) y el resto sigue. Con la interfaz real no se llega a uno: la búsqueda solo muestra mods que sirven para la instancia. El aviso en pantalla se vio con el simulador |
| «Actualizar todo» | OK: se dejó una versión vieja de Sodium en `mods.json` (carpeta de prueba) y el plan lista solo Sodium; después, «todos tus mods ya están en su versión más nueva» |
| Quitar un mod **sin** dependientes (Lithium) y uno **con** dependientes (Sodium con Iris) | OK: el primero pide una confirmación sencilla; el segundo muestra quién lo necesita y se quitan juntos; los archivos desaparecen de la carpeta |
| Un `.jar` puesto a mano | OK: aparece como «Agregado a mano» al abrir «Instalados» y no se toca |
| **Jugar** esa instancia | OK: abre la ventana «Minecraft* 1.20.1» (el asterisco lo pone Fabric) y el menú principal; el log dice `Loading Minecraft 1.20.1 with Fabric Loader 0.20.1` y `Loading 72 mods` (Fabric API trae decenas de módulos) y lista appleskin, dynamic_fps, entityculling, fabric-api, ferritecore, immediatelyfast, jade, modmenu, mousetweaks… las instalaciones de la receta; «Cerrar el juego» lo termina |

Una instalación de unos pocos mods pequeños tarda menos de un segundo; la mayor parte del tiempo está en armar el plan (varios pedidos a Modrinth).

**Hallazgo (no es un fallo de Infernales).** Un `.jar` falso puesto a mano (texto con extensión `.jar`) hace que Fabric cierre el juego con código 1 antes de abrir la ventana: es lo que hace Fabric con un archivo que no es un mod. Infernales lo muestra como «Agregado a mano» y no lo toca, así que quitarlo es cosa de la persona. Una mejora futura puede avisarlo antes de jugar.

**Lo que no se probó con la red real.** Cortar la red: el cliente HTTP de la app no usa el proxy del sistema ni se puede cortar un adaptador sin tocar la PC de la persona, así que los errores del servicio (`mods.source_unreachable`, `mods.source_busy`) se comprobaron con el simulador: el mensaje sale traducido y con «Reintentar». Tampoco se probó un mod con conflicto (`incompatible`) contra Modrinth.

## Recorrido de Mi PC (2026-12-02)

`node scripts/matrix-my-pc.mjs --exe <app> [--screenshots <carpeta>]`: la app real (`npm run tauri -- build --no-bundle`, commit de `feat/mi-pc-ui`), el hardware **de esta PC** (Windows 11, i7-1355U, 12 núcleos lógicos, 31,7 GB de RAM, Intel Iris Xe) y Minecraft 1.20.1, en una carpeta de datos nueva que se borra al terminar. Capturas de la ventana en [`evidencia/mi-pc/`](evidencia/mi-pc/). Las instancias se crean por el comando `create_instance` (no es lo que se prueba) y la pantalla se maneja por sus `data-*` y la tabla.

| Paso | Resultado |
|---|---|
| Abrir Mi PC y leer el equipo | OK: lo que muestra la pantalla coincide con `detect_hardware` (procesador, 12 núcleos, 31,7 GB, Iris Xe «Detectado»; disco y pantalla «No se pudo leer», como documenta ARQUITECTURA 18). |
| Corregir a mano | OK: «ocho» → «Escribí un número, por ejemplo 8.»; «0» → «entre 1 y 1024» (el error del núcleo, traducido); 12 → 2 núcleos queda «Corregido por vos · Se había detectado: 12 núcleos» y `hardware.json` solo tiene `cpu_threads: 2`. **Sobrevive a cerrar y abrir la app.** «Usar lo detectado» lo borra del archivo. |
| Nivel de la PC | OK: «Básica» (la placa integrada manda), con una línea por parte: placa (hasta Básica), memoria y procesador (hasta Alta). |
| **Instancia que nunca se jugó** (sin `options.txt`) | OK: «Ahora» dice «Sin valor todavía»; con partículas destildadas se aplica y **crea** `options.txt` con exactamente `renderDistance:8`, `maxFps:60` y `graphicsMode:0`; `instance.json` cambia solo `memory_mb` (8192 → 2048) y `jvm_arguments`; «Deshacer» borra el archivo y deja `instance.json` **idéntico byte por byte**. |
| Instancia con `options.txt` del jugador | OK: se cambian solo las líneas pedidas; `lang`, `fov`, `guiScale` y `version` quedan como estaban; deshacer devuelve los dos archivos **idénticos byte por byte** (SHA-256). La confirmación dice qué se restaura y de cuándo. |
| Fila de mods de rendimiento (instancia Fabric) | OK: nace sin tildar; tildada, aplicar no instala nada y ofrece «Ver los mods para instalar», que abre Mods con el resumen de la receta (Sodium, Lithium, FerriteCore, ImmediatelyFast, Entity Culling y Fabric API) **en la bandeja, sin ningún `.jar` nuevo**; descartar la bandeja no deja nada. |
| **Jugar 1.20.1 con lo aplicado** (una vez) | OK: ventana «Minecraft 1.20.1» y menú principal. El `java.exe` corre con **`-Xmx2048M`** y `-XX:+UseG1GC -XX:+ParallelRefProcEnabled -XX:MaxGCPauseMillis=200`, o sea con lo que Mi PC escribió en `instance.json`. El `options.txt` tenía `lang:es_ar` y `guiScale:3` del jugador y el juego **los leyó** (menú en español rioplatense, captura `mi-pc-7-game.png`). Sin procesos sueltos al cerrar. |

**Qué no queda demostrado.** Minecraft 1.20.1 **no reescribe** `options.txt` mientras corre ni al cerrarlo desde el launcher, así que no hay una prueba directa de que haya dibujado a 8 chunks o limitado a 60 cuadros; está probado que el archivo queda con los valores y que el juego lo lee (idioma, tamaño de la interfaz), y que la memoria y los argumentos de Java llegan al proceso. Ver la distancia de dibujo exige abrir un mundo (F3), que no se hizo. Una versión que no es la 1.20.1 no se probó.

**Dos arranques del juego.** En la primera corrida con el binario correcto el juego abrió y cerró bien, pero el script falló por errores propios (comparaba `memory_mb` como número cuando `instance.json` guarda `{ "max": … }` y contaba las líneas por factor con un selector equivocado); se corrigieron y se volvió a correr entera, con un segundo arranque, que es el de la tabla. Un primer intento había fallado antes de abrir nada porque el binario era de `cargo build --release` a secas (ver arriba).

## Casos difíciles

Corridos con la app instalada y repetidos con un binario de producción compilado con los arreglos de esta tanda (`--exe`).

| Caso | Resultado |
|---|---|
| Ruta de datos con espacios y tildes (`prueba ñandú`) | OK: 1.8.9 (natives en carpeta) y 1.16.5 jugaron desde esa ruta. |
| Cancelar a mitad de la instalación y reanudar (1.12.2) | OK: cancela con 14 MB en disco y **ningún** `.part`; al reanudar baja solo lo que falta (1.299 archivos, 159 MB) y no repite lo ya bajado. |
| Archivos dañados y «Reparar» | OK: se cambió un byte (mismo tamaño) del cliente, de una librería, de un recurso y de un archivo de Java; «Reparar» los dejó con su hash original y el juego abrió después. |
| Memoria máxima 512 MB y 16 GB | OK: ambas abren y llegan al menú. Valores fuera de rango o que no son un número dan un mensaje con el rango (ver abajo). |
| Nombre de jugador | OK: vacío, `ab`, con espacio, `ñandú`, 17 letras, `Steve-99` y `x<y>` se rechazan con un mensaje claro; `Steve_99` llega al juego y al chip de la cuenta. |
| Cerrar la ventana de Infernales con el juego abierto | OK: el juego sigue y el proceso del launcher queda sin ventana; al cerrar el juego el launcher sale 1,3 s después. |
| Dos instancias de la misma versión a la vez (1.12.2 y 1.20.1) | OK con el arreglo: abren los dos juegos. Con la app instalada fallaba (ver abajo). |

## Fallos encontrados y arreglados

| Fallo | Arreglo (con su prueba) |
|---|---|
| Un segundo juego de una versión ya abierta dejaba **a medio borrar** la carpeta de natives del primero (Windows no deja borrar archivos en uso) y mostraba «Revisá el espacio libre y los permisos». Pasaba también en 1.20.1: el juego deja ahí sus propios archivos. | `fix(infra)`: la carpeta de natives lleva un registro (`.infernales-natives`) y, si ya está completa para los mismos jars, no se toca. Pruebas en `natives_tests.rs` (con un archivo abierto sin compartir borrado). |
| Un nombre de jugador con espacio decía «(no )» con un carácter invisible. | `fix(ui)`: mensaje propio («no puede tener espacios»). |
| Una memoria que no es un número («mucha», «8 GB», «2,5») se cambiaba en silencio por la recomendada. | `fix(ui)`: el asistente la rechaza con el rango. |
| El error de memoria mayor a la del equipo salía suelto en el asistente. | `fix(ui)`: sale junto al campo de memoria. |
| Muchos mensajes de error no decían qué hacer. | `fix(ui)`: todos los de red, archivos y juego lo dicen, en los dos idiomas. |
| En 1.16.5 con la cuenta sin conexión «Multiplayer» y «Minecraft Realms» salían en gris. | `fix(domain)`: propiedades de JVM que apuntan el servicio de permisos de esa `authlib` a un puerto cerrado (decisión 0021). Prueba: comando de las nueve versiones de la matriz sobre sus JSON reales. |
| El error de una memoria por debajo del mínimo decía «entre 512 y 65536 MB» aunque el equipo permitiera menos. | `fix(app)`: dice el tope real del equipo. Prueba en `error_tests.rs` y en `memory_advice.rs`. |

## Observaciones sin arreglar

- «Cerrar el juego» desde el launcher termina el proceso y Windows informa **código 1** (límite conocido, `ARQUITECTURA.md` 14).
- Con la sesión de Windows bloqueada las capturas de `--screenshots` salen en blanco o en negro (el juego sigue funcionando y los clics llegan): hay que correr los scripts con la pantalla desbloqueada para ver las imágenes.
- Una vez, en la primera corrida de la matriz con `--multiplayer`, 1.12.2 falló en «Cerrar el juego» (el botón del launcher no estaba habilitado); no se repitió en la segunda corrida ni se pudo explicar.
- Solo se cierra con `SC_CLOSE` (el botón X): un `WM_CLOSE` crudo deja colgados los juegos con LWJGL 2 (1.8 a 1.12). Es una particularidad del juego, no del launcher.

## Lo que no se verificó

Linux y macOS; Windows sobre ARM; cuentas Microsoft (no existen todavía); entrar a un mundo o a un servidor de verdad (solo se llegó al rechazo de `localhost`) y el chat con la cuenta sin conexión; versiones antiguas (beta/alfa), snapshots y la 1.7.x en esta corrida; la instalación sin conexión; discos casi llenos.
