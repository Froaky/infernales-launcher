# features/account

La cuenta del jugador: el chip de la barra superior y el diálogo "Cuenta".

- `account.store.svelte.ts`: la cuenta guardada, el diálogo (abrir, cancelar, guardar) y el error de validación que devuelve el núcleo. `openDialog(afterSave)` deja una acción pendiente para cuando el jugador guarda un nombre (la usa "Jugar" cuando falta la cuenta).
- `components/`: `AccountChip`, `AccountDialog` y `AccountForm` (solo presentan).

Qué NO es: no valida el nombre (lo hace el núcleo y se muestra su error traducido) y no inicia sesión con Microsoft (la pestaña está deshabilitada, "Pronto").
