# 0009. Memoria del equipo: cómo se lee y qué reglas se derivan, con `sysinfo` solo en Windows

- **Estado:** Aceptada
- **Fecha:** 2026-12-01

## Contexto

La historia E4-04 pide límites de memoria "según la RAM del equipo" y valores por defecto sensatos. El dominio no puede leer el sistema, así que hace falta un puerto (`SystemMemory`) y un adaptador. Las reglas de `AGENTS.md` prohíben `unsafe` en nuestro código y piden justificar cada dependencia con la lista de `docs/RENDIMIENTO.md` §7.

Cómo se puede leer la RAM total sin `unsafe`:

| Sistema | Forma | Peso |
|---|---|---|
| Linux | Leer `/proc/meminfo` (línea `MemTotal`, en kB) | Ninguna dependencia |
| macOS | `sysctl -n hw.memsize` (por ruta absoluta, argumentos en arreglo, sin shell) | Ninguna dependencia |
| Windows | No hay archivo ni comando confiable: `wmic` ya no viene en Windows 11 reciente, PowerShell tarda más de un segundo en arrancar y `systeminfo` es lento. La API es `GlobalMemoryStatusEx`, que exige `unsafe` | Hace falta una dependencia que encapsule la llamada |

## Decisión

- Puerto `SystemMemory::total_mb() -> Option<u32>`: `None` cuando no se pudo leer; las reglas caen entonces a los límites fijos de siempre (2.048 MB por defecto, 65.536 MB de tope), así que una lectura fallida nunca bloquea al jugador. Se lee a pedido y se guarda por ejecución (`OnceLock`): nada en segundo plano.
- Linux y macOS se leen como en la tabla, sin dependencias. Windows usa **`sysinfo` 0.37, solo en Windows** (`[target.'cfg(windows)'.dependencies]`), con `default-features = false` y solo la *feature* `system`, y solo se pide la RAM (`MemoryRefreshKind::nothing().with_ram()`).
- Reglas puras en el dominio (`launch/memory_advice.rs`):
  - `recommended_memory_mb(total)`: la mitad de la RAM, entre 2.048 y 8.192 MB, **nunca más de la mitad** de la RAM (con 2 GB de RAM sugiere 1.024), nunca menos de 512 MB, en pasos de 256 MB. Poca RAM → 2 GB cuando el equipo lo permite; más de 8 GB de heap casi nunca ayudan al juego y alargan las pausas del recolector.
  - `highest_memory_mb(total)`: tres cuartos de la RAM en pasos de 256 MB, dentro del rango fijo de `Memory` (512 a 65.536). El resto queda para el sistema y el propio launcher.
  - `MemoryAdvice` junta ambas, elige la recomendada cuando el jugador no elige y rechaza (`AboveComputer`) lo que pase del tope.
- `instance_limits` informa `total_memory_mb`, `recommended_memory_mb` y un `max_memory_mb` que ahora depende del equipo; `create_instance` usa la recomendada cuando no se elige memoria y ambos comandos rechazan lo que supere el tope.

## Medición (lista de `docs/RENDIMIENTO.md` §7)

1. ¿Se resuelve con la biblioteca estándar? Linux y macOS sí; Windows no, sin `unsafe`.
2. Peso: `cargo bloat --release --crates -p infernales-app` (2026-12-01): `sysinfo` **211 bytes** de código propio (casi todo se resuelve en `windows`, que ya estaba por Tauri: 3,4 KiB), `ntapi` y `memchr` ya en el árbol o despreciables. Con **todo** el trabajo del H5 núcleo (ajustes, logs, copia, comandos, `sysinfo`), la compilación de `release.yml` del 2026-12-01 mide un ejecutable de 5.193,5 KiB (antes 4.994,5 KiB) y un instalador de 1.991,8 KiB (antes 1.871,8 KiB): el presupuesto es de 6 MiB y 8 MiB, y quedan en el 85 % y el 24 %. El aumento es del código nuevo del núcleo y de los comandos, no de la dependencia.
3. Dependencias que trae: `ntapi` (nuevo, solo Windows), `objc2-io-kit` (nuevo en el `Cargo.lock`, pero solo se compila en macOS y `sysinfo` es una dependencia de Windows: no se compila en ningún caso), `windows` 0.61 (ya estaba, misma versión que Tauri), `memchr` y `libc` (ya estaban).
4. *Features*: solo `system`.
5. Licencia: MIT, compatible (`cargo deny` pasa).
6. Mantenimiento: activo; sin avisos de seguridad (`cargo deny`/`cargo audit`).
7. Equivalente en el árbol: no hay otra forma de pedir la RAM en Windows.
8. Suma menos de 100 KB: la decisión se registra igual porque entra una dependencia nueva.

## Alternativas consideradas

| Alternativa | Por qué no |
|---|---|
| `windows-sys` y llamar a `GlobalMemoryStatusEx` | Exige `unsafe` en nuestro código. |
| PowerShell o `wmic` | Lento o ausente; un proceso externo por una lectura. |
| `sysinfo` en todos los sistemas | Sin necesidad en Linux y macOS, donde alcanza con un archivo y un comando. |
| Dejar la RAM sin leer y un tope fijo | No cumple la historia: un equipo de 4 GB aceptaría 64 GB. |

## Consecuencias

- **Buenas:** límites reales por equipo sin `unsafe` en el repositorio y sin tocar el peso del ejecutable de forma apreciable.
- **Costos o riesgos:** una dependencia más (`sysinfo`) y su transitiva `ntapi` en Windows. En máquinas virtuales con memoria dinámica el total puede cambiar durante la ejecución; no se vuelve a leer. Las rutas de Linux y macOS se prueban con el análisis del texto y en el CI de Linux, no en macOS.
- **Qué hay que hacer a partir de ahora:** si alguna vez se agrega otra dependencia que ya exponga la RAM (por ejemplo para la pantalla "Mi PC"), reemplazar esta lectura por la misma. "Mi PC" no la necesitó: el resto del hardware se lee sin dependencias (decisión [0021](0021-lectura-del-hardware.md)) y la RAM sigue saliendo de acá.
