# features/play

El flujo de jugar de cada instancia: instalar lo que falta, abrir el juego y seguirlo hasta que se cierra.

- `play-machine.ts`: máquina de estados **pura** (`idle`, `preparing`, `launching`, `running`, `exited`, `repaired`, `failed`) alimentada con los eventos del contrato. Tolera que el núcleo avise el juego abierto antes de dar por terminada la operación.
- `play.store.svelte.ts`: un estado por instancia; `play`, `repair` (la misma operación con las mismas etapas y la misma cancelación, termina en `repaired` en lugar de abrir el juego y no pide cuenta) y `retry` (repite lo último que hizo la instancia); escucha `operation-progress`, `operation-finished` y `game-state`; si falta la cuenta (`account.missing`) pide el diálogo de cuenta y sigue jugando al guardar.
- `components/`: `PlayPanel` (botón Jugar con la barra, "Cerrar el juego" y la consola), `PlayProgress` (etapa, archivos, MB, archivo en curso sin rutas absolutas, Cancelar) y `PlayResult` (código de salida o error).

El progreso se anuncia a lectores de pantalla solo al cambiar de etapa; los números que cambian diez veces por segundo no.

Qué NO es: no lista instancias (`library`), no muestra el log (`game-console`) y no decide cuándo una instancia se puede borrar (solo informa `isBusy`).
