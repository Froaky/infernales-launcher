# fonts

Fuentes propias de la interfaz, servidas desde el propio paquete (la CSP solo permite `font-src 'self'`; no se pide nada a Google en tiempo de ejecución). Se declaran en `../../styles/fonts.css`.

| Archivo | Familia | Pesos | Licencia | Tamaño |
|---|---|---|---|---|
| `BigShouldersDisplay-latin.woff2` | Big Shoulders Display (títulos, `--f-display`) | 800–900 (variable) | SIL OFL 1.1, ver `OFL-BigShouldersDisplay.txt` | 35.436 bytes |
| `SchibstedGrotesk-latin.woff2` | Schibsted Grotesk (texto, `--f-body`) | 400–700 (variable) | SIL OFL 1.1, ver `OFL-SchibstedGrotesk.txt` | 46.752 bytes |

Total: 82.188 bytes, contra el presupuesto de 150 KB de `docs/RENDIMIENTO.md`.

## Origen y huellas

Son los archivos `latin` que Google Fonts sirve para las familias y los pesos de las maquetas de `design/` (Big Shoulders Display `wght@800..900`, Schibsted Grotesk `wght@400..700`), descargados el 2026-12-01 sin modificarlos. El subconjunto `latin` cubre U+0000–00FF (incluye las letras del español: ñ, á, é, ¿, ¡), la puntuación general, el euro y la marca registrada.

| Archivo | Origen | SHA256 |
|---|---|---|
| `BigShouldersDisplay-latin.woff2` | https://fonts.gstatic.com/s/bigshouldersdisplay/v24/fC1_PZJEZG-e9gHhdI4-NBbfd2ys3SjJCx1czNDu.woff2 | `698f9960927e7b5a0c38e5bf388cd0a6e42d855062fe70366cf5057664e39401` |
| `SchibstedGrotesk-latin.woff2` | https://fonts.gstatic.com/s/schibstedgrotesk/v7/Jqz55SSPQuCQF3t8uOwiUL-taUTtap9Gayo.woff2 | `4c8b93f431d462c696e12b9d6a033feb3394d36e66e781357c496b95d8a75e05` |

Proyectos originales: https://github.com/xotypeco/big_shoulders y https://github.com/schibsted/schibsted-grotesk. Los textos de licencia son los `OFL.txt` de esos repositorios.

## Qué NO es

- No incluye la tipografía mono de las maquetas (JetBrains Mono): `--f-mono` usa la monoespaciada del sistema para no cargar otra fuente (`docs/RENDIMIENTO.md` §4).
- No incluye `latin-ext` ni otros alfabetos. Si la interfaz se traduce a un idioma que los necesite, se agrega el subconjunto y se revisa el presupuesto.

## Cómo actualizarlas

Descargar el nuevo archivo, reemplazarlo, actualizar la tabla de huellas y comprobar `just size`.
