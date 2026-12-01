# 0017. Instalar mods: resolver en el núcleo, bajar a una carpeta de paso y mover todo o nada

- **Estado:** Aceptada
- **Fecha:** 2026-12-01

## Contexto

Instalar un mod es poner código de terceros en una carpeta que el juego ejecuta. Hay que decidir qué recibe el núcleo de la interfaz, qué verifica, en qué orden toca el disco, qué pasa si algo falla a mitad, cómo se recuerda lo instalado y qué se hace con los jars que puso el jugador.

## Decisión

**La interfaz solo nombra cosas.** Los comandos de instalar y actualizar reciben ids (instancia, proyectos) o el id de una receta. **Nunca** una dirección, un nombre de archivo ni un hash: el núcleo vuelve a pedirlo todo a Modrinth y lo resuelve cada vez (el resumen "Para instalar" que se mostró y la instalación se calculan por separado; si Modrinth publicó una versión entre medio, manda la nueva y el informe lo dice). Los campos de más que mande la interfaz se ignoran.

**Resolución de dependencias** (reglas puras en `launcher-domain/mods/plan.rs`): se instalan las `required`; `optional` y `embedded` no; `incompatible` se informa. Topes: **6** niveles de profundidad, **48** mods por plan, **128 MiB** por archivo, **512 MiB** por plan, **16** proyectos pedidos a la vez. Un ciclo termina (cada mod entra una vez). Cada mod elegido se resuelve sobre una **copia** del estado: si falla (sin versión compatible de algo que necesita, un conflicto, un tope), se descarta la copia y el mod queda "dejado afuera" con su motivo, sin dejar dependencias a medias y sin frenar al resto de una receta. Si el autor fijó la versión de una dependencia y esa versión sirve para la instancia, se usa **esa**; si no, la mejor. La mejor es la **última versión estable** (`release`), después `beta`, después `alpha`.

**Conflictos:** un mod que declara `incompatible` con otro del mismo plan o ya instalado, o que otro rechaza, **no se instala**: se informa con el nombre del otro. Para saber lo que ya está instalado sin red, `mods.json` guarda de cada mod `requires` e `incompatible`.

**Orden de la instalación** (la que hace que sea todo o nada):

1. Se resuelve el pedido otra vez (etapa `resolving_mods`).
2. Cada archivo se baja a `instances/<id>/mods-staging/` (**fuera** de la carpeta del juego) y se verifica contra el SHA-512 y el tamaño (decisión 0015). El juego no vio nada.
3. Se escribe `mods.json` (atómico: `.tmp` y renombrar).
4. Los archivos verificados se mueven a `game/mods/`, todos o ninguno; si uno falla, se devuelven los ya movidos (con copia de lo que reemplazaron) y se restaura el `mods.json` anterior.
5. Se borran los archivos de las versiones reemplazadas (salvo que la nueva tenga el mismo nombre).
6. Se borra la carpeta de paso, **siempre**, también si falló o se canceló.

Un corte entre 3 y 4 deja registros de archivos que no están (la lista los muestra con "falta el archivo" y la próxima instalación los repara), nunca archivos que nadie conoce. Reinstalar es idempotente: lo que ya está igual no se baja ni se reescribe, y el orden de `mods.json` no cambia.

**Nombres de archivo:** `ModFileName` es el único camino. Se queda con lo que hay después de la última `/` o `\`, cambia por `_` lo que no sea letra, dígito o `. - _ + ( ) @ espacio`, exige `.jar`, evita los nombres reservados de Windows (`con`, `nul`, `com1`…), recorta a 100 caracteres y lo valida otra vez con `RelativePath`. Si choca con otro jar de la carpeta (el del jugador incluido, sin distinguir mayúsculas) se llama `nombre-2.jar`. `mods.json` solo acepta nombres que ya estén en esa forma.

**Lo del jugador no se toca.** Los `.jar` de `game/mods/` que no están en `mods.json` se listan como "externos"; nunca se borran, se reemplazan ni se cuentan como dependencias. Quitar un mod solo borra archivos que `mods.json` nombra.

**Nada se abre.** Un jar es un zip; no se descomprime, no se lee, no se ejecuta. Solo se baja, se hashea, se mueve y se borra.

**Quitar:** si otros mods necesitan el que se quita (directa o indirectamente), no se quita sin quitarlos también; se informa quiénes. Las dependencias que ya nadie necesita (y no eligió el jugador) se ofrecen, no se quitan solas. Los archivos se borran primero y la lista se guarda después. **Duplicar** una instancia copia también `mods.json`.

## Alternativas consideradas

| Alternativa | Por qué no |
|---|---|
| Bajar directo a `game/mods/` con el `.part` actual | Un corte deja un jar entero pero sin verificar junto a otros, y el juego lo cargaría. |
| Que la interfaz mande el plan y el núcleo lo ejecute | Una interfaz comprometida podría mandar direcciones o hashes; la regla es que no pueda. |
| Escribir `mods.json` después de mover los archivos | Un corte deja jars sin registro: parecen del jugador y nunca se actualizan ni se quitan, y pueden duplicar un mod. |
| Instalar también las dependencias opcionales | Instala más código de terceros del que el jugador pidió. |
| Un mod incompatible se instala igual con un aviso | "No se instala en silencio" vale también para lo contrario: no se instala algo que el autor dice que rompe el juego. |

## Consecuencias

- **Buenas:** una cancelación, un corte o un hash que no coincide no dejan nada en la carpeta del juego; los mods del jugador están a salvo; la lista de "qué instalé y por qué" permite quitar y actualizar sin red.
- **Costos o riesgos:** cada mod tiene dos pedidos a Modrinth al resolver una dependencia; una instalación grande nunca pasa de unas decenas. Mover dos archivos entre carpetas del mismo volumen es atómico por archivo, no del conjunto (por eso la copia de lo reemplazado).
- **Qué hay que hacer a partir de ahora:** actualizar el cargador o la versión de Minecraft de una instancia (hoy no existe) debería revisar sus mods con este mismo plan.
