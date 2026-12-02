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
| RAM con la ventana abierta y sin juego | ≤ 150 MB (memoria privada, suma de procesos) | `scripts/measure-memory.ps1` |
| RAM del launcher mientras se juega | ≤ 30 MB (modo juego, sin ventana) | Muestreo |
| CPU en reposo | Cercano a 0 % | `scripts/measure-memory.ps1` |
| Memoria pico durante una descarga | ≤ 20 MB, sin importar el tamaño del archivo | Prueba con un archivo grande |

Una regresión de más del **5 %** sobre un presupuesto no se acepta sin una decisión registrada.

**Primera medición del instalador (2026-12-01):** `Infernales_0.1.0_x64-setup.exe` pesa **1,83 MiB** (1.916.708 bytes) con el perfil *release* de la sección 2, `installMode = currentUser` y WebView2 por `downloadBootstrapper` (no se empaqueta ningún runtime). El presupuesto de 8 MB se mantiene: queda un margen grande para las historias que faltan, y bajarlo sería una decisión de producto. Lo que más lo haría crecer es cambiar el modo de WebView2: `embedBootstrapper` suma unos 1,8 MB y `offlineInstaller`, unos 127 MB, así que ese ajuste requiere una decisión registrada. `just size` y `release.yml` lo comprueban en cada compilación.

**Medición después de las pantallas del H5 (2026-12-01, corrida 46662515634 de `release.yml`):** el instalador pesa **1,96 MiB** (2.053.196 bytes) y el ejecutable, **5.222 KiB**. JS + CSS comprimido (todo `dist`, incluida la pantalla de Ajustes, que se carga aparte la primera vez que se abre) pasó de 41,7 a **54,8 KiB**, contra 100 KiB; las fuentes siguen en 80,3 KiB. Con las dos pantallas de ajustes, los diálogos y el simulador fuera del paquete, el margen sigue siendo de casi la mitad.

**Medición después del núcleo de mods (H6, 2026-12-01, `cargo bloat --release -p infernales-app --crates`, mismo perfil *release*):** el ejecutable de la app pasó de **5.222 KiB** (5.347.328 bytes, después de las pantallas del H5) a **5.457 KiB** (5.588.480 bytes): **+235 KiB** por todo el núcleo de mods (dominio, casos de uso, adaptador de Modrinth, recetas, comandos, `serde_json` ya estaba), contra el presupuesto de 6 MB (6.144 KiB). De ese aumento, `sha2` (la única dependencia nueva, ya presente en el árbol por Tauri) pesa **18,1 KiB** en `.text`; `launcher_infra` entero, 134,8 KiB. La interfaz no cambia de tamaño: no hay pantallas nuevas, solo tipos. El resumen de `just size` y `release.yml` mide el instalador y la interfaz de la corrida.

**Medición después de las pantallas de mods (H6, 2026-12-01, `just size` con el binario de producción de `feat/h6-ui`):** JS + CSS comprimido pasó de 54,8 a **77,5 KiB** (todo `dist`, contra 100 KiB), de los cuales la pestaña Mods es un fragmento aparte de **8,5 KiB** que se carga la primera vez que se abre (el resto del aumento son los stores de mods, que la biblioteca necesita para mostrar la cantidad de mods de cada instancia, y la pantalla única de «Nueva instancia»). El ejecutable pasó a **5.624 KiB** (5.758.976 bytes; presupuesto 6.144 KiB) porque ahora lleva la interfaz embebida más grande; el instalador, sin cambios de peso relevantes (**1.871,8 KiB**). Las fuentes siguen en 80,3 KiB. Los resultados de la búsqueda se paginan de a 20 filas, así que no hace falta una lista virtualizada para los mods; la de versiones sí lo está.

**Medición después de la pantalla Mi PC (E10, 2026-12-02, `just size` con el binario de `tauri build --no-bundle`):** JS + CSS comprimido pasó de 77,5 a **94,0 KiB** (todo `dist`, contra 100 KiB). La pantalla es un fragmento aparte de **5,5 KiB** (`MyPcView`) más 1,2 KiB de lógica compartida con los stores, que se carga la primera vez que se abre la pestaña; las 92 cadenas nuevas en español e inglés suman unos 3,3 KiB (van en el paquete de traducciones, como todas) y el resto son los stores y los estilos. Sin dependencias nuevas. El ejecutable pasó de 5.624 a **5.755 KiB** (presupuesto 6.144 KiB). El margen que queda en JS + CSS es de 6 KiB: la próxima pantalla grande tendrá que recortar o registrar una decisión. En reposo la pantalla no hace nada: `detect_hardware` y `recommend_tuning` se piden al abrirla (una vez cada una), sin sondeos ni temporizadores.

**Memoria y CPU (2026-12-01, Windows 11, WebView2 158, instalador de la corrida 46640478122 de `release.yml` instalado con `/S`, biblioteca vacía, ventana abierta y en reposo, carpeta de datos temporal):** la métrica del presupuesto es la **memoria privada** (*working set* privado, la columna "Memoria" del Administrador de tareas) sumada entre `infernales-app.exe` y sus procesos `msedgewebview2.exe`. La mide `scripts/measure-memory.ps1` (ver abajo). Resultado, igual en tres corridas:

| Medida | Valor |
|---|---|
| **Memoria privada total (la del presupuesto)** | **94,2 MB**, contra 150 MB |
| `infernales-app.exe` (1 proceso) | 3,5 MB |
| WebView2 (6 procesos) | 90,7 MB |
| *Private bytes* (memoria comprometida) | 156,2 MB |
| *Working set* sumado (cuenta varias veces lo compartido) | 369 MB |
| CPU en reposo | 0,03 a 0,05 s de procesador en 30 s (0,10 a 0,16 % de un núcleo, 0,01 % de los 12) |

La primera medición, de **352 MB**, sumaba el *working set* y estaba inflada: cuenta varias veces las páginas que los procesos de WebView2 comparten. Con memoria privada el presupuesto de 150 MB se cumple con margen. Una cifra distinta, los *private bytes*, queda unos 6 MB por encima de 150 MB: no es la métrica del presupuesto (cuenta memoria reservada que todavía no se tocó), pero se registra para ver su tendencia. Justo después de abrir la ventana la CPU es mayor (0,14 s en los primeros 10 s, cuando la interfaz termina de cargar); por eso hay que dejar la app en reposo unos segundos antes de medir. Todavía no se midió con una biblioteca llena ni con el juego abierto.

**Cómo medir.** Con la app abierta y en reposo: `powershell -NoProfile -ExecutionPolicy Bypass -File scripts/measure-memory.ps1` (`-Seconds` cambia la ventana de CPU, 10 por defecto; `-BudgetMb` el presupuesto). Para medir una copia instalada sin tocar los datos propios, abrirla con `INFERNALES_DATA_DIR` apuntando a una carpeta temporal. El script no abre ni cierra nada.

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
- `scripts/measure-memory.ps1` mide la memoria privada y la CPU en reposo de una app abierta (se corre a mano, en Windows). El script de arranque (`measure-startup`) todavía no existe.
- `scripts/smoke-installer.ps1 -Installer <ruta>` instala el instalador con `/S`, abre la app con una carpeta de datos temporal, comprueba que sigue viva y con ventana, desinstala y comprueba que no queda ni la carpeta de instalación ni la entrada de desinstalación. `release.yml` lo corre en el trabajo `smoke` con el instalador recién compilado, y un fallo detiene el release. Se niega a correr si Infernales ya está instalado, porque lo desinstalaría.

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
