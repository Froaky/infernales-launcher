# 0018. Las recetas son archivos del repositorio, embebidos al compilar

- **Estado:** Aceptada
- **Fecha:** 2026-12-01

## Contexto

La historia E9-01 pide que el jugador elija un objetivo ("que corra más fluido", "shaders", "minimapa") y el launcher instale los mods necesarios. Qué mod va en cada receta es una decisión de curaduría: afecta qué código de terceros se instala con un clic. Hay que decidir dónde vive esa lista y cómo cambia.

## Decisión

- Cada receta es un JSON en `recipes/` (id, nombre y descripción en español e inglés, y la lista de mods por *slug* de Modrinth con el motivo de cada uno en los dos idiomas). El esquema está en `docs/RECETAS.md`.
- Se **embeben al compilar** (`include_str!` en `launcher-infra/src/recipes.rs`): **no se lee disco ni red al ejecutar**. Una receta solo cambia con un cambio revisado del repositorio y una versión nueva del launcher.
- Una receta nombra **proyectos, no versiones**: la versión se elige al instalar, para la versión de Minecraft y el cargador de la instancia, con las mismas reglas que cualquier instalación (verificación, dependencias, conflictos).
- Al planear una receta para una instancia, un mod que no existe para su versión (o no existe en Modrinth) **se informa como aviso** y el resto sigue.
- Las pruebas validan que todas las recetas parsean, que no se repiten ids ni *slugs*, que los *slugs* están bien formados, que el id es el nombre del archivo y que **cada archivo de `recipes/` está embebido**. `scripts/check-recipes.mjs` (usa la red; **no** entra en `just check` ni en CI) comprueba que cada *slug* existe en Modrinth y tiene versiones de Fabric para las últimas versiones de Minecraft.

## Alternativas consideradas

| Alternativa | Por qué no |
|---|---|
| Bajar las recetas de un servidor o del repositorio al ejecutar | Es un sondeo de red más y una forma de cambiar qué se instala sin revisión ni versión; también sumaría un dominio. |
| Recetas por versión exacta de los mods | Se pudren a los pocos días y obligan a publicar el launcher por cada versión de un mod. |
| Recetas escritas en Rust | Cada cambio de curaduría exigiría tocar código y no lo podría revisar quien no programa. |
| Que cada jugador cree las suyas | Fuera de alcance de esta etapa; el formato queda listo para ello (E9-04 trae los packs `.mrpack`). |

## Consecuencias

- **Buenas:** revisables por PR, sin red ni disco al ejecutar, con prueba de que ninguna está rota.
- **Costos o riesgos:** un mod que Modrinth retire se ve como aviso hasta que se publique una versión; por eso existe el script de verificación manual.
- **Qué hay que hacer a partir de ahora:** correr `node scripts/check-recipes.mjs` al agregar o cambiar una receta y de vez en cuando; agregar el archivo también a `SOURCES` (la prueba lo exige).
