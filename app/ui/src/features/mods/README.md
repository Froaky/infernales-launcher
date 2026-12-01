# features/mods

La pestaña **Mods**: instalar y administrar los mods de una instancia con cargador (hoy, Fabric) sin pasos manuales y sin jerga. Se carga aparte la primera vez que se abre (como Ajustes).

Tres entradas, siempre con el selector de instancia arriba (con una sola instancia ya viene elegida):

- **«¿Qué querés lograr?»**: las recetas de `list_recipes` en tarjetas (nombre y descripción en el idioma de la interfaz, y qué mods instala y por qué).
- **Buscar mods**: texto, orden y páginas de 20; el ícono de cada fila se pide a pedido con `get_mod_icon` (de a cuatro) y, mientras llega o si falla, hay un marcador. Cada mod abre su detalle (versión que se instalaría, si ya está instalado y lo que necesita).
- **Instalados**: lo que hay en la instancia con su versión y su razón (lo elegiste vos / lo necesita otro mod / agregado a mano, que se muestra pero no se toca), «Quitar» y «Actualizar todo».

La **bandeja «Para instalar»** (a la derecha) es el único camino a una instalación: elegir una receta, agregar mods o «Actualizar todo» llama a `plan_mod_install` / `plan_mod_updates` y muestra cada mod con su versión y tamaño, cuáles son dependencias («lo necesita Iris»), un indicador de compatibilidad, los avisos de lo que se deja afuera y el total. Confirmar llama a `install_mods` / `update_mods` **con solo ids**, muestra el progreso por etapas con cancelación y, al terminar, un resumen de lo que quedó. Quitar un mod llama antes a `plan_mod_removal`: si otros lo necesitan, lo muestra y no lo quita sin confirmar que se quitan juntos; las dependencias que quedan huérfanas se ofrecen en una casilla que empieza apagada.

- `mods.store.svelte.ts`: la instancia de la pestaña, cuál de las tres entradas está abierta y las recetas. Apunta los otros stores a la misma instancia (solo si tiene cargador) y no la cambia mientras se instalan mods.
- `install-tray.store.svelte.ts`: la bandeja. Estados `idle`, `planning`, `ready`, `installing`, `done`, `cancelled`, y los fallos de planear o de instalar. La respuesta de un plan viejo se descarta si ya se pidió otro. Solo `confirm()` instala, y solo desde un plan que se mostró.
- `mod-search.store.svelte.ts`: la búsqueda, la cola de íconos y el detalle de un mod (lo que necesita sale de planear su instalación sola).
- `installed-mods.store.svelte.ts`: la lista, la cantidad de mods de cada instancia (para la biblioteca) y el flujo de quitar.
- `plan-summary.ts`, `tray-source.ts`, `removal.ts`, `search-page.ts`, `pretty-slug.ts`: lógica **pura** (cuentas del plan, qué se pidió, quién necesita a quién, páginas), con sus pruebas.
- `components/`: `ModsView` (arma la pantalla), `InstancePicker`, `NeedsLoader` (instancia de Minecraft normal o sin instancias: explica y ofrece «Crear instancia con mods»), `RecipeList`, `ModSearch`, `ModRow`, `ModIcon`, `ModDetail`, `InstalledList`, `RemovalDialog`, `InstallTray`, `TrayPlan`, `TrayResult`. El progreso reutiliza `PlayProgress` de la feature `play`.

Todo el texto está en `es.json` y `en.json`; los errores `mods.*` los traduce el núcleo. Teclado en todo (botones, radios y `<details>` nativos), foco visible y sin animaciones.

Qué NO es: no resuelve versiones, dependencias ni hashes (lo hace el núcleo; la interfaz nunca manda direcciones ni hashes), no crea instancias (`new-instance`, que abre con «Con mods» elegido) ni juega (`play`).
