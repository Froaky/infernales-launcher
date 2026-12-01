# features/new-instance

La pantalla de «Nueva instancia»: **una sola pantalla** (decisión 0020) con «¿Qué querés jugar?», la versión, el nombre de la instancia, el nombre de jugador (solo mientras no hay cuenta) y, dentro de «Avanzado», la memoria y el cargador de mods.

- `new-instance.store.svelte.ts`: el estado de la pantalla, las versiones de cada grupo (se piden una sola vez), los cargadores que soporta cada versión (`listLoaders`, solo cuando la persona quiere mods y una vez por versión), los límites de `getInstanceLimits` y los errores del núcleo, que se muestran junto al campo que corresponde (nombre, jugador, memoria, versión, cargador). Al crear guarda antes el nombre de jugador si hizo falta y avisa con `onCreated(instancia, intención)`: `play` empieza a jugar; `mods` abre la pestaña Mods.
- `version-list.ts`: lógica **pura** de la lista: qué canales pide cada filtro (Estables, Snapshots, Antiguas), qué filas dibujar (ventana virtual), cómo mueven la selección las teclas.
- `error-field.ts`: a qué campo pertenece cada código de error.
- `components/`: `NewInstanceDialog` (el `<dialog>` y los botones, fijos abajo en una ventana baja), `KindPicker` (opciones con botones de radio nativos), `ModsOption` (qué cargador usa «Elegí por mí» y qué pasa si la versión no tiene), `VersionField` y `VersionList` (la versión elegida y, al cambiarla, la lista virtualizada, un `listbox` accesible por teclado), `AdvancedFields` (memoria y cargador).

La versión empieza en la **primera estable**, el nombre en «Mi mundo» y la memoria en la **recomendada para el equipo**, salvo que la persona ya haya escrito otra. El camino rápido son dos clics: «Crear instancia» y «Crear y jugar».

«Un pack listo» se ve deshabilitado con «Pronto».

Qué NO es: no valida el nombre ni la memoria (lo hace el núcleo), no agrega la instancia a la lista ni empieza a jugar por su cuenta (avisa con `onCreated`).
