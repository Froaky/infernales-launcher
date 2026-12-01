# Recetas de mods

Una **receta** es un objetivo que el jugador elige ("que corra más fluido", "shaders", "minimapa") y que instala varios mods de una vez. Son archivos JSON del repositorio (`recipes/`), revisables por PR y **embebidos al compilar**: el launcher no lee disco ni red para conocerlas (decisión [0018](decisiones/0018-recetas-embebidas.md)).

Una receta **nombra proyectos de Modrinth, no versiones ni archivos**. Al instalarla para una instancia, el núcleo busca la mejor versión de cada mod para su versión de Minecraft y su cargador, suma las dependencias requeridas, verifica cada archivo (SHA-512 y tamaño) y muestra el resumen "Para instalar" antes de confirmar. Un mod que no existe para esa instancia se informa como aviso y el resto sigue.

## Recetas que vienen con el launcher

| Id | Nombre (es) | Mods |
|---|---|---|
| `smooth-performance` | Que corra más fluido | `sodium`, `lithium`, `ferrite-core`, `immediatelyfast`, `entityculling` |
| `shaders` | Shaders | `iris`, `sodium` |
| `minimap` | Minimapa | `xaeros-minimap`, `xaeros-world-map` |
| `quality-of-life` | Mejoras para jugar mejor | `modmenu`, `appleskin`, `jade`, `mouse-tweaks`, `dynamic-fps` |

Verificadas contra la API de Modrinth el 2026-12-01 (`node scripts/check-recipes.mjs`): los 14 mods existen y tienen versiones de Fabric para Minecraft 26.3, 26.2 y 26.1.2 (las tres últimas estables) y también para 1.20.1.

## Esquema (versión 1)

```json
{
  "schema_version": 1,
  "id": "shaders",
  "name": { "es": "Shaders", "en": "Shaders" },
  "description": {
    "es": "Luces, sombras y agua realistas. Los shaders se eligen después dentro del juego.",
    "en": "Realistic light, shadows and water. You pick the shaders later, inside the game."
  },
  "mods": [
    { "slug": "iris",   "reason": { "es": "Carga los shaders en el juego.", "en": "Loads shaders into the game." } },
    { "slug": "sodium", "reason": { "es": "Iris lo necesita, y además mejora los cuadros por segundo.", "en": "Iris needs it, and it also improves the frame rate." } }
  ]
}
```

| Campo | Regla |
|---|---|
| `schema_version` | Debe ser `1`. |
| `id` | De 3 a 40 caracteres: minúsculas, dígitos y `-`, empezando con una letra. **Es el nombre del archivo** (`recipes/<id>.json`). |
| `name`, `description` | Texto en `es` y en `en`; ninguno puede estar vacío. Con *voseo* en español, sin jerga. |
| `mods` | De 1 a 16 mods, en el orden en que se muestran. |
| `mods[].slug` | El *slug* del proyecto en Modrinth (lo que sale en `modrinth.com/mod/<slug>`): minúsculas, dígitos, `-` y `_`. Sin repetidos. |
| `mods[].reason` | Qué aporta el mod, en `es` y en `en`. Una frase para quien no sabe de mods. |

Los campos que no figuran en la tabla se ignoran.

## Cómo agregar o cambiar una receta

1. Creá `recipes/<id>.json` con el esquema de arriba.
2. Sumala a `SOURCES` en `crates/launcher-infra/src/recipes.rs` (con `include_str!`). Una prueba falla si hay un archivo en `recipes/` que no está ahí.
3. Corré `node scripts/check-recipes.mjs`: usa la red y comprueba que cada *slug* existe en Modrinth y tiene versiones de Fabric para las últimas versiones de Minecraft. **No** corre con `just check` ni en CI.
4. Corré `just check`: las pruebas validan que todas las recetas parsean, que no se repiten ids ni *slugs* y que los *slugs* están bien formados.
5. En el PR explicá por qué cada mod va en la receta. Una receta instala código de terceros con un clic: no se suman mods por moda; se prefieren los mantenidos, de código abierto y que hacen lo que dicen.

## Criterios de curaduría

- Solo mods **del lado del cliente o que no cambian las reglas** del mundo (la receta es para jugar mejor, no para modificar la partida de otros).
- Mods con versiones de Fabric para las últimas versiones de Minecraft y para las versiones que más se juegan.
- Una receta chica: lo que el jugador pidió y nada más. Lo que esos mods necesitan lo suma el núcleo como dependencia.
