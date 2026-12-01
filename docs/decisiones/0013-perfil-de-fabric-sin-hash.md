# 0013. Perfiles de Fabric: se aceptan sin hash propio, por HTTPS y desde la lista cerrada

- **Estado:** Aceptada
- **Fecha:** 2026-12-01

## Contexto

Para jugar con Fabric hay que bajar su *perfil*: un JSON (`/v2/versions/loader/<mc>/<build>/profile/json` en `meta.fabricmc.net`) que hereda de la versión de Minecraft (`inheritsFrom`) y agrega la clase principal, los argumentos y las librerías del cargador. A diferencia del manifiesto de Mojang, **el servicio de Fabric no publica ningún hash de ese JSON** (ni en una cabecera ni en un índice aparte), así que no hay con qué comprobarlo antes de usarlo. Además, el servicio lo vuelve a generar: el perfil de la misma compilación cambió de `releaseTime` entre dos pedidos de un mismo día.

Sus librerías sí se pueden comprobar: las más comunes (ASM, Mixin) traen `sha1` dentro del perfil; el cargador (`fabric-loader`) y `intermediary` no, y se verifican con el `.sha1` que publica el repositorio Maven (ver sección 12 de `ARQUITECTURA.md`).

## Decisión

- El perfil se acepta **sin hash propio**. El riesgo queda así: quien pueda alterar la respuesta de `meta.fabricmc.net` (el propio servicio, o la conexión TLS) puede hacer que el juego arranque con otra clase principal, otros argumentos de JVM u otras librerías con su propio hash. Es el mismo nivel de confianza que ya tiene el `.sha1` de un artefacto Maven (sección 12): detecta corrupción y cortes, no un servidor comprometido.
- Se limita así: solo **HTTPS**, solo los dominios de la lista cerrada (`meta.fabricmc.net` para el perfil y `maven.fabricmc.net` para las librerías; no se agrega ningún dominio), tope de 8 MiB de lectura y una comprobación de que la respuesta **es el perfil pedido**: el `id` es `fabric-loader-<build>-<minecraft>` y hereda de esa versión de Minecraft. Un perfil que no lo cumple es `InvalidData`.
- Toda librería que nombra el perfil pasa por el mismo `Downloader` verificado que el resto (hash publicado o `.sha1` de Maven; sin ninguno de los dos no se instala).
- Todo ocurre **a pedido**: nada consulta a Fabric en segundo plano. Al crear una instancia se pide la lista de compilaciones de esa versión de Minecraft una vez (unos 600 KB sin comprimir, porque el cliente HTTP no negocia compresión); al instalar, jugar o reparar se pide el perfil de la compilación guardada en la instancia (unos 3 KB).
- El perfil **no se guarda en disco**: se vuelve a pedir cada vez que se instala, juega o repara, y se resuelve en memoria. Es lo que hacen las versiones de Mojang. Si el servicio no responde, esas operaciones fallan con `loader.unreachable` aunque los archivos ya estén; jugar sin red una instancia de Fabric no está soportado todavía.
- La compilación del cargador que se instala es la **última marcada `stable`** por Fabric, elegida una sola vez al crear la instancia y guardada en `instance.json`. No se actualiza sola.

## Alternativas consideradas

| Alternativa | Por qué no |
|---|---|
| Fijar (incluir en el launcher) el SHA-1 de cada perfil | Fabric regenera el perfil; el hash quedaría viejo en horas y haría falta publicar una versión del launcher por cada compilación del cargador. |
| Guardar el perfil en disco la primera vez | Un archivo que nadie verifica y que se leería en cada arranque: más superficie, y no cambia la confianza en el primer pedido. Queda como mejora para jugar sin red. |
| Instalar con el instalador oficial `.jar` de Fabric | Ejecutar código descargado y sin verificar, y pedirle al jugador un paso manual. El perfil es solo datos. |
| Pedir `/v2/versions/loader` (39 KB, todas las compilaciones) en lugar de la lista por versión | No dice si Minecraft soporta esa versión; habría que sumar otro pedido (`/game`, 30 KB). El pedido por versión es la respuesta autorizada (`400` si no soporta) y se hace una vez por instancia nueva. |
| Aceptar `gzip` para bajar los 600 KB a 20 KB | Suma una *feature* a `reqwest` (y su descompresor) por un pedido ocasional; se reevalúa si la lista se pide con más frecuencia (por ejemplo, en el asistente). |

## Consecuencias

- **Buenas:** una instancia de Fabric se instala y se juega sin pasos manuales, con el mismo descargador, la misma cancelación y el mismo progreso que las de Minecraft; no se suma ningún dominio.
- **Costos o riesgos:** el perfil es el único archivo que se usa sin comprobar un hash; la defensa es HTTPS, la lista cerrada y la coherencia con lo pedido. Jugar sin conexión una instancia de Fabric falla hasta que se guarde el perfil.
- **Qué hay que hacer a partir de ahora:** si Fabric publica algún día una firma o un hash del perfil, usarlo; si la interfaz pide la lista de compilaciones seguido, evaluar la compresión o un caché a pedido.
