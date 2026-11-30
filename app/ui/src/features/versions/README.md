# features/versions

Pantalla mínima: lista las versiones estables de Minecraft que devuelve el núcleo, con estados de carga y de error (con reintento).

- `versions.store.svelte.ts`: estado de la vista (`loading` / `ready` / `failed`).
- `components/VersionsView.svelte`: presentación.

Qué NO es: no instala ni lanza nada, ni decide qué versiones mostrar (eso lo hace el caso de uso `ListVersions`).
