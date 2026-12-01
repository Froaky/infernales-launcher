# app

La aplicación de escritorio de Infernales (Tauri 2, solo Windows por ahora).

- [`src-tauri/`](src-tauri/README.md): la raíz de composición en Rust. Arma los adaptadores, los inyecta en los casos de uso y los expone como comandos delgados.
- [`ui/`](ui/): la interfaz (Svelte 5 + TypeScript + Vite). Habla con el núcleo solo a través de `ui/src/lib/api`.

## Comandos (desde `app/ui`, salvo los de Tauri)

| Comando | Qué hace |
|---|---|
| `npm install` | Instala las dependencias de la interfaz y el CLI de Tauri. |
| `npm run check` | Tipos de TypeScript y Svelte (`svelte-check`). |
| `npm run build` | Compila la interfaz a `ui/dist`. |
| `npm run tauri -- dev` (desde `app/`) | Abre la app en modo desarrollo (levanta Vite y la ventana). |
| `npm run tauri -- build` (desde `app/`) | Genera el ejecutable y el instalador NSIS. |

## Probar sin tocar la carpeta real

- `INFERNALES_DATA_DIR=<ruta absoluta>` hace que la app (y la CLI) usen esa carpeta de datos.
- `VITE_MOCK_API=1 npm run dev` (en `ui/`) abre la interfaz en un navegador común con un núcleo simulado; ver `ui/src/lib/api/README.md`.

## Tipos generados

Los tipos de `ui/src/lib/api/generated/` salen de Rust con `ts-rs`; no se editan a mano. Se regeneran con `cargo test -p infernales-app`.

## Qué NO es

No contiene reglas de negocio: eso vive en `crates/`.
