# 0019. Modrinth: `User-Agent` propio, límite de pedidos respetado y caché corta en memoria

- **Estado:** Aceptada
- **Fecha:** 2026-12-01

## Contexto

Modrinth pide que cada cliente se identifique con un `User-Agent` que nombre el programa y dónde está su repositorio, y limita a **300 pedidos por minuto** por IP (cabeceras `X-Ratelimit-Limit`, `-Remaining` y `-Reset`; con `429` cuando se pasa). `AGENTS.md` prohíbe los sondeos y los pedidos en segundo plano, y la privacidad del jugador manda: sin datos personales ni correo en ningún pedido.

## Decisión

- **`User-Agent`:** `infernales-launcher/<versión> (github.com/Froaky/infernales-launcher)`, el mismo para todos los servicios (antes era `Infernales-Launcher/<versión>`, sin el repositorio). Nombra el programa y su repositorio público, nada del jugador ni de su equipo. Una prueba comprueba que no lleva `@`.
- **Nada en segundo plano.** Cada pedido nace de algo que el jugador hace (buscar, abrir un mod, planear, instalar, actualizar). No hay temporizadores ni precarga.
- **Caché en memoria de un minuto** (hasta 48 respuestas, de hasta 512 KiB cada una), por dirección. Evita pedir de nuevo lo que la pantalla de detalle acaba de leer cuando se planea una instalación, y que una página de resultados se repita al volver. No se escribe en disco.
- **Pedidos agrupados:** `/projects?ids=` y `/versions?ids=` (de a 50), y las versiones de un proyecto ya filtradas por el servidor (`game_versions` y `loaders`) y **sin changelog** (`include_changelog=false`), que puede ser largo.
- **Ante un `429`:** se espera lo que pida la cabecera (`Retry-After`, o `X-Ratelimit-Reset` en segundos), con un máximo de **15 s** por espera y **2** reintentos; si Modrinth pide más, o se acaban los reintentos, el error es `mods.source_busy` con los segundos que pidió. Nunca se insiste en un bucle.
- **Los íconos** salen de `cdn.modrinth.com`, que no cuenta para el límite de la API (decisión 0016).
- **Ningún dominio nuevo:** `api.modrinth.com` y `cdn.modrinth.com` ya estaban en la lista cerrada.
- **Dato real que importa:** Iris 1.7.6 fija como dependencia la versión `0.5.12-beta.2` de Sodium (la última estable para 1.20.1 es la 0.5.13). Se respeta lo que el autor fijó cuando sirve para la instancia, así lo que se instala es lo que el autor probó; una actualización (`update_mods`) lleva Sodium a la última estable.

## Alternativas consideradas

| Alternativa | Por qué no |
|---|---|
| Caché en disco de búsquedas y proyectos | Datos que cambian rápido (descargas, versiones nuevas), un archivo más que invalidar y nada que justifique la complejidad. |
| Un `User-Agent` distinto solo para Modrinth | Es el mismo programa; un solo valor evita dos fuentes de verdad. |
| Esperar lo que pida Modrinth sin tope | Una interfaz colgada por minutos; mejor decirle al jugador cuánto esperar. |
| Mirar `X-Ratelimit-Remaining` y frenar antes | Con pedidos que solo nacen de acciones del jugador no se llega al límite; sería código sin caso real. |

## Consecuencias

- **Buenas:** un cliente educado con Modrinth, sin datos personales, sin tráfico que el jugador no haya pedido.
- **Costos o riesgos:** hasta un minuto de datos viejos en una búsqueda repetida. Resolver una dependencia son dos pedidos (el proyecto y sus versiones); un plan típico queda por debajo de los 30.
- **Qué hay que hacer a partir de ahora:** si algún día se agrega otra fuente (CurseForge), implementa `ModSource` y registra su dominio con otra decisión.
