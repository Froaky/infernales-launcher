# features/new-instance

El asistente de tres pasos para crear una instancia: qué jugar, qué versión, nombre y memoria.

- `new-instance.store.svelte.ts`: los pasos, las versiones de cada grupo (se piden una sola vez), los límites del comando `getInstanceLimits` y los errores del núcleo, que se muestran junto al campo que corresponde.
- `version-list.ts`: lógica **pura** de la lista: qué canales pide cada filtro (Estables, Snapshots, Antiguas), qué filas dibujar (ventana virtual), cómo mueven la selección las teclas.
- `error-field.ts`: a qué campo pertenece cada código de error.
- `components/`: `NewInstanceDialog` (el `<dialog>` y los botones), un componente por paso y `VersionList` (la lista virtualizada, un `listbox` accesible por teclado).

La memoria empieza en la **recomendada para el equipo** (`recommended_memory_mb` de `getInstanceLimits`), salvo que el jugador ya haya escrito otra.

Solo "Minecraft normal" está activo; "Con mods" y "Pack listo" se ven deshabilitados con "Pronto".

Qué NO es: no valida el nombre ni la memoria (lo hace el núcleo) y no agrega la instancia a la lista (avisa con `onCreated`).
