# features/delete-instance

El diálogo que confirma el borrado de una instancia.

- `delete-instance.store.svelte.ts`: qué instancia se va a borrar, el error y el borrado. Su `confirm()` es el único lugar de la interfaz que manda `confirmDeletingWorlds: true`. No abre el diálogo para una instancia que está instalando o con el juego abierto, y vuelve a comprobarlo al confirmar.
- `components/DeleteInstanceDialog.svelte`: nombra la instancia y avisa que se pierden sus mundos.

Qué NO es: no decide si una instancia está ocupada (se lo pregunta a quien lo arma, ver `composition.ts`) ni actualiza la lista (avisa con `onDeleted`).
