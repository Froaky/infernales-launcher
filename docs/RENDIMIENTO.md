# Rendimiento y livianidad

Infernales tiene que ser **liviano en peso y en uso de recursos**: un launcher no debería competir con el juego por la memoria ni por el procesador. Este documento fija los presupuestos y las técnicas.

> **Estado de los números:** son **objetivos iniciales**, todavía no medidos. Se confirman o se ajustan con mediciones reales en H0 (esqueleto) y H4 (interfaz). Una vez medidos, se vuelven umbrales que la integración continua hace cumplir.

## 1. Presupuestos

| Métrica | Objetivo | Cómo se mide |
|---|---|---|
| Instalador de Windows (NSIS) | ≤ 8 MB | Tamaño del artefacto en CI |
| Ejecutable del launcher | ≤ 6 MB | Tamaño del binario y `cargo bloat` |
| JS + CSS inicial (comprimido) | ≤ 100 KB | Informe del *build* |
| Fuentes | ≤ 150 KB en total | Tamaño de los `.woff2` |
| Arranque hasta que se puede usar | ≤ 1 s en un equipo medio | Script de medición |
| RAM con la ventana abierta y sin juego | ≤ 150 MB (suma de procesos) | Muestreo |
| RAM del launcher mientras se juega | ≤ 30 MB (modo juego, sin ventana) | Muestreo |
| CPU en reposo | Cercano a 0 % | Muestreo |
| Memoria pico durante una descarga | ≤ 20 MB, sin importar el tamaño del archivo | Prueba con un archivo grande |

Una regresión de más del **5 %** sobre un presupuesto no se acepta sin una decisión registrada.

**Primera medición del instalador (2026-12-01):** `Infernales_0.1.0_x64-setup.exe` pesa **1,83 MiB** (1.916.708 bytes) con el perfil *release* de la sección 2, `installMode = currentUser` y WebView2 por `downloadBootstrapper` (no se empaqueta ningún runtime). El presupuesto de 8 MB se mantiene: queda un margen grande para las historias que faltan, y bajarlo sería una decisión de producto. Lo que más lo haría crecer es cambiar el modo de WebView2: `embedBootstrapper` suma unos 1,8 MB y `offlineInstaller`, unos 127 MB, así que ese ajuste requiere una decisión registrada. `just size` y `release.yml` lo comprueban en cada compilación.

**Primera medición de memoria y CPU, con el instalador de esa misma corrida (2026-12-01, Windows 11, WebView2 158, biblioteca vacía y ventana abierta):** `infernales-app.exe` usa **27 MB** y sus 6 procesos de WebView2 suman **325 MB**, unos **352 MB en total** contra el presupuesto de 150 MB de la tabla de arriba. El número está **inflado**: es la suma del *working set*, que cuenta varias veces las páginas compartidas entre procesos; falta repetirlo con memoria privada (lo que muestra el Administrador de tareas) antes de sacar conclusiones. Si WebView2 no cabe en el presupuesto, hay que registrar una decisión que lo corrija o lo explique (el *modo juego* de la sección 3 ya libera ese proceso al jugar). La CPU en reposo fue de **0,00 s en 10 s**.

## 2. Rust: peso del ejecutable

```toml
# Cargo.toml del workspace
[profile.release]
opt-level = "s"       # prioriza tamaño sin sacrificar demasiado la velocidad
lto = true            # optimiza entre crates
codegen-units = 1     # mejor optimización a costa de compilar más lento
panic = "abort"       # sin la maquinaria de desenrollado
strip = true          # quita símbolos de depuración
incremental = false
```

- **Dependencias con las *features* justas.** `default-features = false` y solo lo que se usa:
  - `reqwest` con `rustls` (sin OpenSSL ni `native-tls`) y sin *features* por defecto.
  - `tokio` solo con los módulos que se usan (`rt`, `fs`, `io-util`, `sync`, `time`), y pocos hilos de trabajo.
  - `zip` solo con `deflate`.
- **Sin crates pesados para tareas chicas.** Evitar `regex`, `chrono` y `anyhow` si alcanza con la biblioteca estándar, `time` o `thiserror`.
- **Funciones `async` en traits nativas** y genéricos en lugar de `dyn` + `async-trait`.
- **`tracing` con nivel máximo fijado en *release*** (`release_max_level_info`) para quitar los registros de depuración del binario.
- **Prohibido comprimir el ejecutable con empaquetadores** (UPX y similares): disparan falsos positivos de antivirus y arruinan la confianza.
- La CLI (`launcher-cli`) no se incluye en el instalador, así que puede usar un *parser* mínimo de argumentos (por ejemplo `lexopt`) en vez de uno grande.

## 3. Tauri y Windows

- **Usa el WebView2 del sistema.** No se empaqueta un navegador. Es la razón de que el instalador pese unos MB y no cientos.
- **Instalador NSIS**, más chico que MSI.
- **Permisos mínimos** en las *capabilities* de Tauri y sin plugins que no se usen.
- **Una sola ventana.** Sin ventanas ocultas ni vistas web adicionales.
- **Modo juego:** al lanzar Minecraft, la opción "cerrar la interfaz" **destruye la ventana** (libera el proceso del WebView2, la parte que más memoria usa) y deja solo el proceso Rust con un ícono de bandeja. Al cerrar el juego se reabre la ventana o se sale, según el ajuste. Así el launcher casi no ocupa memoria mientras se juega.

## 4. Interfaz: peso y consumo

- **Svelte compila a código mínimo**, sin un *runtime* grande.
- **Cero librerías de componentes, de íconos o de animación.** CSS propio con las variables de `tokens.css`.
- **División del código por pantalla:** cada pestaña se carga con `import()` dinámico la primera vez que se abre.
- **Listas largas virtualizadas** (más de ~100 ítems): versiones de Minecraft y resultados de mods dibujan solo lo visible.
- **Animaciones solo con `transform` y `opacity`**, respetando `prefers-reduced-motion`. Nada que fuerce *layout* en cada cuadro.
- **Íconos SVG en línea** (un solo *sprite* propio), sin fuentes de íconos.
- **Fuentes propias en `.woff2`, con *subset* latino**, `font-display: swap` y solo los pesos usados. La tipografía mono de las maquetas se reemplaza por la **monoespaciada del sistema** (`ui-monospace, Consolas`) para no cargar otra fuente.
- **Imágenes de mods** (desde el CDN de Modrinth): `loading="lazy"`, tamaño chico y caché en disco.
- **Sin sondeos desde la interfaz.** Todo se actualiza por eventos que emite el núcleo.

## 5. Red y disco

- **Descargas en flujo:** el archivo se baja, se hashea y se escribe en **un solo recorrido**, con un búfer fijo (~64 KB). Nunca se carga entero en memoria.
- **Concurrencia acotada:** 8 descargas en paralelo por defecto, con reintentos y espera creciente. Un servidor cortado no consume CPU en un bucle.
- **HTTP/2 y reutilización de conexiones;** se aceptan respuestas comprimidas.
- **Caché con `ETag` / `If-None-Match`** para los manifiestos: si no cambió, no se vuelve a bajar ni a interpretar.
- **No se vuelve a descargar nada con hash válido.** Instalar de nuevo una versión solo baja lo que falta.
- **Escritura atómica:** archivo temporal y `rename`. Una descarga a medias nunca queda marcada como válida.
- **Librerías y recursos compartidos entre instancias,** con enlaces duros cuando el sistema de archivos lo permite, para no duplicar gigas.
- **Limpieza de caché por antigüedad,** a pedido del usuario.
- **Registros acotados:** el visor de logs del juego guarda un tope de líneas (por ejemplo 5.000) en un búfer circular.

## 6. Cómo se hace cumplir

- `just size` calcula el tamaño del instalador, del ejecutable y de la interfaz, y falla si supera un presupuesto.
- `cargo bloat --release --crates` muestra qué dependencia pesa cuánto. El informe se adjunta al PR.
- `cargo tree -d` detecta versiones duplicadas de una misma dependencia.
- `cargo machete` elimina dependencias que no se usan.
- `scripts/measure-startup` y `scripts/measure-memory` registran arranque y memoria. Se corren en CI sobre un equipo de referencia y los resultados se guardan para ver la tendencia.

## 7. Lista de verificación para agregar una dependencia

Completarla en la descripción del PR. Si algo no se puede responder, no se agrega.

1. ¿Se resuelve con la biblioteca estándar o con ~30 líneas propias?
2. ¿Cuánto suma al ejecutable? (`cargo bloat` antes y después.)
3. ¿Qué dependencias trae? (`cargo tree -p <crate>`.)
4. ¿Se activaron **solo** las *features* necesarias?
5. ¿La licencia es compatible con GPL-3.0? (`cargo deny`.)
6. ¿Tiene mantenimiento activo y sin avisos de seguridad? (`cargo audit`.)
7. ¿Ya hay algo equivalente en el árbol de dependencias?
8. Si suma más de ~100 KB, se registra una decisión en `docs/decisiones/`.
