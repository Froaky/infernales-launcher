# features/game-console

La consola del juego: la salida en vivo de un juego abierto.

- `game-log.ts`: reglas puras (tope de 5.000 líneas, texto para copiar, si el desplazamiento está al final).
- `game-console.store.svelte.ts`: guarda las líneas de cada instancia, escucha `onGameLog` y se repuebla con `getGameLog` al abrirla (sin perder las líneas que llegan mientras lee). Ofrece `copyLog` y `openLogsFolder` (los logs de cada partida están en disco, ver `app/src-tauri/README.md`).
- `clipboard.ts`: copia con `navigator.clipboard.writeText` y, si WebView2 lo rechaza, con un `<textarea>` oculto y `execCommand('copy')`. Hay que llamarlo directo desde el clic (hace falta el gesto del usuario).
- `components/GameConsole.svelte`: muestra las líneas (las de stderr se distinguen por color, borde y texto para lectores de pantalla), sigue el final mientras el jugador no suba, y tiene dos botones: "Copiar log" (portapapeles) y "Abrir carpeta de logs".

Qué NO es: no sabe si el juego está abierto (eso es `play`) ni interpreta el contenido del log.
