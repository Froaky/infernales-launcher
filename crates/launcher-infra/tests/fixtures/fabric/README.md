# Fixtures del servicio de Fabric

Respuestas reales de `https://meta.fabricmc.net/v2/versions`, capturadas el 2026-12-01 y usadas
por las pruebas del adaptador (`src/loaders/fabric_tests.rs`). Son metadatos públicos: no
incluyen ningún archivo del juego ni del cargador, y las pruebas no los descargan.

| Archivo | Pedido | Qué se conservó |
|---|---|---|
| `game-versions.json` | `GET /v2/versions/game` | 10 de las 539 versiones: las 6 primeras (snapshots recientes) y `1.21.1`, `1.20.1`, `1.16.5` y `1.14`. |
| `loaders-for-1.20.1.json` | `GET /v2/versions/loader/1.20.1` | Las 4 primeras de las 255 compilaciones, de la más nueva a la más vieja. Cada entrada está completa; la respuesta entera pesa unos 600 KB. |
| `../versions/fabric-loader-0.20.1-1.20.1.json` | `GET /v2/versions/loader/1.20.1/0.20.1/profile/json` | El perfil entero, ya registrado con su SHA-1 en `../versions/README.md`. |

Los dos archivos de esta carpeta se recortaron quitando entradas de la lista (cada entrada que
queda es la original) y se escribieron con sangría de 2 espacios.

## Cómo responde el servicio a lo que no soporta

Para una versión de Minecraft que Fabric no soporta (`1.7.10`), el 2026-12-01:

- `GET /v2/versions/loader/1.7.10` responde `400` con el cuerpo `[]`.
- `GET /v2/versions/loader/1.7.10/0.20.1/profile/json` responde `400` con el texto
  `no mappings version found for 1.7.10`.
- `GET /v2/versions/loader/1.20.1/9.9.9/profile/json` responde `400` con el texto
  `no loader version found for 9.9.9`.

El adaptador lo toma como "sin compilaciones" y "no soportado", no como una falla del servicio.

## Cómo actualizar

Volver a pedir las URL de la tabla, recortar igual y revisar las expectativas de
`fabric_tests.rs` (cantidades y compilación estable).
