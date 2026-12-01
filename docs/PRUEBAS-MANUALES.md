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
```

- `--versions 1.8.9,1.20.1,latest` elige las versiones (`latest` es la última estable); `--port` fija el puerto de depuración (por defecto uno libre); `--screenshots <carpeta>` guarda una captura de la ventana de cada juego (solo de esa ventana, con `PrintWindow`); `--json <archivo>` guarda los resultados; `--help` lista el resto.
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

## Observaciones sin arreglar

- «Cerrar el juego» desde el launcher termina el proceso y Windows informa **código 1** (límite conocido, `ARQUITECTURA.md` 14).
- En 1.16.5 con la cuenta sin conexión el botón «Multiplayer» sale en gris (no en 1.8.9, 1.12.2 ni 1.18.2). No se encontró la causa: el log solo trae el aviso esperado de Realms. Conviene investigarlo antes de prometer «servidores sin verificación».
- El error de una memoria por debajo del mínimo dice «entre 512 y 65536 MB» (el tope absoluto) aunque el equipo permita menos; el texto de ayuda de arriba sí muestra el rango real.
- Solo se cierra con `SC_CLOSE` (el botón X): un `WM_CLOSE` crudo deja colgados los juegos con LWJGL 2 (1.8 a 1.12). Es una particularidad del juego, no del launcher.

## Lo que no se verificó

Linux y macOS; Windows sobre ARM; cuentas Microsoft (no existen todavía); entrar a un mundo o a un servidor; versiones antiguas (beta/alfa), snapshots y la 1.7.x en esta corrida; la instalación sin conexión; discos casi llenos.
