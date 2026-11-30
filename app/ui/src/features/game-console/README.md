# features/game-console

La consola del juego: la salida en vivo de un juego abierto.

- `game-log.ts`: reglas puras (tope de 5.000 líneas, texto para copiar, si el desplazamiento está al final).
- `game-console.store.svelte.ts`: guarda las líneas de cada instancia, escucha `onGameLog` y se repuebla con `getGameLog` al abrirla (sin perder las líneas que llegan mientras lee).
- `components/GameConsole.svelte`: muestra las líneas (las de stderr se distinguen por color, borde y texto para lectores de pantalla), sigue el final mientras el jugador no suba, y copia todo al portapapeles.

Qué NO es: no sabe si el juego está abierto (eso es `play`) ni interpreta el contenido del log.
