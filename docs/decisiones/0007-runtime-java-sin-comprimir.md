# 0007. Bajar el runtime de Java sin comprimir (`raw`)

- **Estado:** Aceptada
- **Fecha:** 2026-11-30

## Contexto

Mojang publica cada archivo de sus runtimes de Java en dos formas: `raw` (sin comprimir) y, en la mayoría de los archivos, `lzma`. Usar `lzma` requiere una dependencia para descomprimir LZMA, que hoy no está en el árbol. La diferencia es grande: medido el 2026-11-30 sobre el manifiesto de `jre-legacy` para `windows-x64`, son **150,2 MB en `raw` contra 45,1 MB con `lzma`** (192 archivos, 158 de ellos con versión `lzma`). Las dos formas salen de `piston-data.mojang.com`, que ya está en la lista cerrada.

## Decisión

Para el H3 se baja solo la forma `raw` y se verifica con su SHA-1 y su tamaño, por el mismo descargador que el resto. No se agrega una dependencia de LZMA por ahora.

## Alternativas consideradas

| Alternativa | Por qué no |
|---|---|
| Usar `lzma` con una crate de descompresión | Suma una dependencia que hay que medir y justificar; se evalúa aparte, con el peso medido. |
| Escribir un descompresor LZMA propio | Mucho código delicado para un ahorro que una librería resuelve mejor. |
| Usar el Java instalado en el sistema | No garantiza la versión que pide cada versión del juego. Se puede sumar más adelante como opción. |

## Consecuencias

- **Buenas:** sin dependencias nuevas, cada archivo se verifica igual que una librería, y el runtime se baja una sola vez y se comparte entre instancias.
- **Costos o riesgos:** unas 3 veces más descarga la primera vez que se usa cada runtime (unos 105 MB de más para `jre-legacy` en Windows).
- **Qué hay que hacer a partir de ahora:** queda como pendiente **reducir la descarga del runtime de Java usando `lzma` cuando una librería pura en Rust pese poco**. Se vuelve a evaluar con `cargo bloat` y la lista de `docs/RENDIMIENTO.md` §7.
