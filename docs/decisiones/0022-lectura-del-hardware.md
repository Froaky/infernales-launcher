# 0022. Lectura del hardware sin dependencias nuevas: `reg.exe`, `/proc`, `lspci` y `system_profiler`

- **Estado:** Aceptada
- **Fecha:** 2026-12-01

## Contexto

"Mi PC" (épica E10) necesita saber cómo es la computadora: procesador, placa de video, RAM, y el disco y la pantalla si es barato. Tiene tres condiciones fijas:

- **Solo lectura, local y sin red** (E10-07, `AGENTS.md` §10): la información del hardware no sale de la PC.
- **A pedido** (`AGENTS.md` §7): nada corre al arrancar ni en segundo plano.
- **Sin `unsafe`** y con la lista de `docs/RENDIMIENTO.md` §7 para cada dependencia nueva.

La RAM ya la lee `SystemMemory` (decisión [0009](0009-memoria-del-equipo.md)). Queda el procesador, las placas de video y, si se puede, el disco y la pantalla. En Windows no hay un archivo que lo diga; las opciones medidas en esta máquina (Windows 11, i7-1355U) son:

| Forma | Tiempo medido | Dependencias | Notas |
|---|---|---|---|
| `powershell.exe -NoProfile -Command "Get-CimInstance Win32_VideoController"` | **~380 ms** arrancando el proceso (129 ms la consulta ya dentro de una sesión) | ninguna | Arrancar PowerShell pesa; además mucha gente lo tiene restringido. |
| `reg.exe query` del registro (la clase de adaptadores de video y la clave del procesador) | **~40 ms** cada una; la lectura completa (2 llamadas más los núcleos) tarda unos **80 ms** | ninguna | `reg.exe` está en toda instalación de Windows. Los nombres son los que el sistema mismo guarda para cada adaptador. |
| Crate `windows` (DXGI / WMI) | rápida | `windows` ya está en el árbol por Tauri, pero usarla exige `unsafe` en nuestro código | Prohibido sin una decisión. |
| `sysinfo` con la *feature* de procesador | rápida | ya está (decisión 0009, solo Windows) | Da el nombre del procesador, pero no las placas de video. No alcanza sola. |
| `wmic` | — | — | Ya no viene en Windows 11 reciente. |

## Decisión

**No se agrega ninguna dependencia.** Cada sistema se lee como texto, con programas del sistema llamados por **ruta absoluta y con los argumentos en un arreglo**, nunca por una shell ni buscándolos en `PATH`:

- **Windows:** `reg.exe` (`%SystemRoot%\System32\reg.exe`) para el nombre del procesador (`HKLM\HARDWARE\DESCRIPTION\System\CentralProcessor\0`) y para las placas de video (`HKLM\SYSTEM\CurrentControlSet\Control\Class\{4d36e968-e325-11ce-bfc1-08002be10318}`, valor `DriverDesc`). Se descartan los adaptadores virtuales o remotos que agregan los programas de streaming. Sin ventana de consola (`CREATE_NO_WINDOW`). No se lee el disco ni la pantalla: no hay forma barata sin `unsafe`.
- **Linux** (compila, **sin probar en una máquina real**): `/proc/cpuinfo`, `lspci -mm` (por ruta absoluta en `/usr/bin`, `/usr/sbin` o `/sbin`) y `/sys/block/*/queue/rotational` para el disco.
- **macOS** (compila, **sin probar en una máquina real**): `sysctl -n machdep.cpu.brand_string` y `system_profiler SPDisplaysDataType`, que da el chip y la resolución en una sola respuesta.
- Los **núcleos lógicos** salen de `std::thread::available_parallelism`; la **RAM**, de `SystemMemory`.

Todo se lee **a pedido** (un caso de uso) y la respuesta se guarda por ejecución (`OnceLock`). Los *parsers* son funciones puras y se prueban en todos los sistemas con salidas guardadas (`crates/launcher-infra/tests/fixtures/hardware/`); lo único que cambia entre sistemas es qué programa se llama. Una lectura que falla deja la parte sin dato y las reglas son prudentes: nunca bloquea al jugador.

Los lectores no tienen tiempo máximo: si uno de esos programas se colgara, el comando se queda esperando en su hilo. `reg.exe`, `lspci` y `sysctl` no lo hacen; `system_profiler` puede tardar unos segundos en una Mac.

## Lista de verificación (`docs/RENDIMIENTO.md` §7)

1. ¿Se resuelve con la biblioteca estándar o ~30 líneas propias? Sí: núcleos con `std`; el resto son llamadas a programas del sistema y *parsers* de texto.
2. Peso en el ejecutable: **ninguna dependencia nueva**; el código propio suma unos pocos KB (ver la medición de `docs/RENDIMIENTO.md`).
3. Dependencias que trae: ninguna.
4. *Features*: no aplica.
5. Licencia: no aplica.
6. Mantenimiento y avisos: no aplica.
7. Equivalente en el árbol: `sysinfo` y `windows` existen pero no alcanzan sin `unsafe` (ver la tabla).
8. Suma menos de ~100 KB: sí; se registra la decisión por la elección entre alternativas.

## Alternativas consideradas

| Alternativa | Por qué no |
|---|---|
| PowerShell con `Get-CimInstance` | ~10 veces más lento solo por arrancar, y suele estar restringido. |
| Crate `windows` con DXGI | Exige `unsafe` en nuestro código. |
| `sysinfo` para todo | No lee las placas de video. |
| Consultar un servicio o una base de datos de GPU en línea | Prohibido: el hardware no sale de la PC (E10-07). La tabla de familias es un dato del repositorio. |
| Leer el disco y la pantalla en Windows con `Get-PhysicalDisk` / `Get-CimInstance` | Cada una arranca un PowerShell (~400 ms) por un dato que no cambia ninguna regla; se puede corregir a mano. |

## Consecuencias

- **Buenas:** cero dependencias y cero `unsafe`; ~80 ms para leer toda la PC en Windows; los *parsers* se prueban en todos los sistemas; una prueba vigila que estos módulos no nombren nada de red.
- **Costos o riesgos:** el texto de `reg.exe` y de `lspci` es el contrato: si un sistema cambia su formato, la parte queda sin dato (no se rompe nada). Linux y macOS no se probaron en máquinas reales. El registro de Windows puede listar un adaptador virtual que el filtro no conoce; el jugador lo corrige a mano.
- **Qué hay que hacer a partir de ahora:** probar los lectores de Linux y macOS en máquinas reales y guardar sus salidas como *fixtures*; si hace falta leer el disco o la pantalla en Windows, evaluar una dependencia con la lista de arriba.
