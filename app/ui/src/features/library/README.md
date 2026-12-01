# features/library

La biblioteca: la grilla de pósters de instancias y el panel de detalle.

- `library.store.svelte.ts`: la lista (cargando, lista, con error) y la instancia elegida. El orden es el que manda el núcleo.
- `selection.ts`: reglas puras de la selección y el color estable de cada póster (derivado del id).
- `components/`: `LibraryView` (arma la pantalla), `PosterGrid`, `Poster`, `InstanceDetail`, `BrokenDetail`, `EmptyLibrary`.

El panel de detalle no sabe jugar, administrar ni borrar: recibe los controles de jugar (`playPanel`) y las acciones y ajustes de la instancia (`manage`) como fragmentos, y avisa con `ondelete` cuando se pide borrar. Una instancia dañada (`status: "broken"`) solo ofrece borrarla.

Qué NO es: no crea instancias (`new-instance`), no juega (`play`) ni borra (`delete-instance`).
