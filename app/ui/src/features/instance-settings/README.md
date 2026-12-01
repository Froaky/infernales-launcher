# features/instance-settings

Los ajustes de una instancia, en un bloque plegable del panel de detalle: memoria, pantalla del juego y argumentos de JVM.

- `settings-draft.ts`: lógica **pura** del borrador (el texto tal como lo escribe el jugador): armar `InstanceSettingsDto`, detectar cambios, a qué campo pertenece cada error del núcleo y dónde cae la memoria recomendada en el control deslizante.
- `instance-settings.store.svelte.ts`: el borrador de la instancia mirada, los límites (`getInstanceLimits`), el estado "guardando / guardado" y los errores del núcleo, cada uno junto a su campo. Guarda memoria, argumentos y ventana **juntos** con `updateInstanceSettings`.
- `components/`: `InstanceSettings` (el bloque y los botones), `MemoryField` (control deslizante, campo numérico y marca de la memoria recomendada), `DisplayField` (ventana del juego, ventana de un tamaño o pantalla completa) y `ArgumentsField` (plegado, uno por línea, con una advertencia).

Mientras la instancia instala, repara o juega, el formulario se deshabilita (el núcleo también lo rechazaría). Los cambios se aplican en el próximo arranque.

Qué NO es: no valida la memoria, los argumentos ni el tamaño (lo hace el núcleo y se muestra su error traducido). Lo único que se comprueba acá es que un lado de la ventana sea un número.
