# 0021. Cuenta sin conexión: el servicio de permisos de 1.16.5 apunta a un puerto cerrado

- **Estado:** Aceptada
- **Fecha:** 2026-12-01

## Contexto

Infernales existe para jugar **sin cuenta premium**: un nombre de jugador y servidores en modo sin verificación (`online-mode=false`). Con la cuenta sin conexión, en **1.16.5** el botón «Multiplayer» (y «Minecraft Realms») del menú principal salía en gris, sin ningún error en el log. En 1.8.9, 1.12.2, 1.18.2, 1.19.4, 1.20.1, 1.20.6, 1.21.1 y 26.3 sale habilitado.

**Causa, comprobada en las clases del juego y de authlib:**

1. El botón está activo según `Minecraft.s()` = «no se pasó `--disableMultiplayer`» **y** `SocialInteractionsService.serversAllowed()`.
2. Al arrancar, el juego pide ese servicio a `authlib 2.1.28` (`createSocialInteractionsService`). Si la creación **lanza** una `AuthenticationException`, el juego registra «Failed to verify authentication» y usa `OfflineSocialInteractions`, que lo permite todo.
3. La creación hace `GET https://api.minecraftservices.com/privileges` con el token de la cuenta (`0` sin conexión). El servicio responde **401 con el cuerpo `{"path": "/privileges"}`**, sin el campo `error`. Esa versión de authlib solo lanza excepción cuando la respuesta trae `error`: lo toma como una respuesta válida en la que todos los privilegios están apagados, y `serversAllowed()` da `false`.

En las demás versiones de la matriz (authlib 1.5, 3.x, 4.x, 6.x y 10.x) el botón sale habilitado sin cambiar nada, así que el defecto es de la serie 2.1 (la de 1.16.5). Cambiar el token no sirve: cualquier valor que no sea de Mojang recibe el mismo 401.

## Decisión

Para una versión cuyo `authlib` es de la serie 2.1 (se lee de las librerías que el JSON de la versión ya declara, una vez resueltas las herencias), el comando lleva cuatro propiedades de JVM que la propia biblioteca documenta (`minecraft.api.*.host`):

```
-Dminecraft.api.auth.host=https://authserver.mojang.com
-Dminecraft.api.account.host=https://api.mojang.com
-Dminecraft.api.session.host=https://sessionserver.mojang.com
-Dminecraft.api.services.host=http://127.0.0.1:1
```

Las tres primeras valen lo mismo que el juego usa de fábrica (la biblioteca ignora el grupo si no están las cuatro). La cuarta apunta al puerto 1 de la propia máquina, donde no escucha nada: la conexión se rechaza al instante, el juego lanza la excepción, registra el aviso y sigue como cuenta sin conexión, con «Multiplayer» y «Minecraft Realms» habilitados. Está en `launcher-domain` (`launch/offline_services.rs`), va antes de la memoria y de los argumentos que el jugador agrega (que pueden pisarla), y las demás versiones no cambian.

**Privacidad y red.** Las propiedades las lee el juego, no el launcher: el launcher no hace ninguna conexión nueva y `AllowedHosts` no cambia. El efecto sobre el juego es **menos tráfico**: deja de mandar a `api.minecraftservices.com` el token `0` y el UUID de la cuenta, algo que no sirve para nada sin cuenta de Microsoft. No se usa un nombre que haya que resolver (`*.invalid`): la dirección es de la máquina, así que no hay consulta de DNS ni tráfico fuera del equipo.

## Alternativas consideradas

| Alternativa | Por qué no |
|---|---|
| `--userType msa` o un token con forma de JWT | El 401 es por el token, no por su forma; el servicio responde igual a cualquier valor inventado. |
| Editar `options.txt` | No hay una opción para eso: el estado sale del servicio, no de una opción del jugador. |
| Aplicar las propiedades a todas las versiones | Las demás ya andan; agregar propiedades de las que el juego no depende es ruido y un riesgo para versiones futuras de authlib (otras reglas de lectura). |
| Reglas por identificador de versión (`1.16.5`) | Se desactualizan con cada perfil (Fabric, Forge, versiones personalizadas); la biblioteca que realmente tiene el defecto es un dato del propio JSON. |
| Un servidor local de autenticación falso | Código nuevo, un puerto abierto y más superficie para resolver algo que una propiedad resuelve. |
| `https://nope.invalid` (como hacen otros launchers) | Funciona, pero hace una consulta de DNS; el puerto cerrado de la propia máquina no sale del equipo. |

## Consecuencias

- **Buenas:** con la cuenta sin conexión, «Multiplayer» queda habilitado en las nueve versiones de la matriz y se llega a conectar (probado contra `localhost`, que rechaza la conexión). Sin mundos de terceros ni EULA aceptado.
- **Costos o riesgos:** el juego registra un error «Failed to verify authentication» al arrancar 1.16.5 (es el camino normal de «sin conexión»). No se probaron las otras 1.16.x ni las 1.17.x (la regla mira la biblioteca, no el número de versión).
- **Qué hay que hacer a partir de ahora:** si el día de mañana hay cuentas de Microsoft, esta regla se aplica solo a la cuenta sin conexión. Si otra serie de authlib muestra un defecto parecido, se agrega a `offline_services.rs` con su fixture y su prueba, no se generaliza.
