# features/instance-actions

Lo que el jugador hace con una instancia entera: renombrar, duplicar, reparar y abrir sus carpetas.

- `instance-actions.store.svelte.ts`: qué diálogo está abierto, el nombre escrito, el estado "copiando…" y los errores del núcleo. Renombrar y duplicar solo cambian la etiqueta y copian la carpeta; **reparar** no hace nada por su cuenta: avisa con `onRepair` y el progreso por etapas y la cancelación son los de `features/play`.
- `copy-name.ts`: el nombre propuesto para una copia, acortado para no pasar el máximo del núcleo.
- `components/`: `InstanceActions` (los botones del panel de detalle) y `ActionDialogs` (un diálogo para los tres casos).

Una instancia que instala, repara o juega no se puede renombrar, duplicar ni reparar (los botones se deshabilitan y el núcleo también lo rechaza). Duplicar copia los mundos.

Qué NO es: no sabe si una instancia está ocupada (se lo pregunta a quien lo arma, ver `composition.ts`), no muestra el progreso de la reparación y no valida el nombre (lo hace el núcleo).
