# 0016. Los íconos de los mods los baja el núcleo y llegan a la interfaz como `data:`

- **Estado:** Aceptada
- **Fecha:** 2026-12-01

## Contexto

Los resultados de Modrinth traen la dirección de un ícono en `cdn.modrinth.com`. La política de contenido de la ventana (`tauri.conf.json`) solo permite imágenes propias y `data:`, y **no se debe aflojar**: la interfaz no puede hablar con ningún dominio por su cuenta, y esa es una de las defensas más fuertes contra una interfaz comprometida o un texto de Modrinth que intente cargar algo.

## Decisión

- La interfaz **nunca recibe una dirección**. Cada mod llega con `has_icon` y el ícono se pide con el comando `get_mod_icon { project_id }`, que devuelve un `data:image/...;base64,...`.
- El núcleo baja el ícono **a pedido** desde `cdn.modrinth.com` (solo ese dominio, más estricto que la lista cerrada, que también tiene Mojang y Fabric), con tope de **512 KiB**, y decide el tipo de imagen **por los bytes**, nunca por lo que diga el servidor: PNG, JPEG, GIF y WebP. **SVG no**: es un documento que puede llevar guiones y enlaces.
- Lo guarda en disco (`cache/mod-icons/<proyecto>.<ext>`, con escritura atómica) y la próxima vez lo sirve de ahí, volviendo a comprobar que sea la imagen que dice ser. Sin red, los íconos ya vistos siguen apareciendo.
- Para no gastar un pedido a la API por ícono, el núcleo recuerda en memoria (hasta 512) las direcciones de los proyectos que acaba de mostrar (`IconAddresses`); si no la conoce, pregunta por el proyecto una vez.
- Si algo falla (sin ícono, sin red, no es una imagen), el comando falla con `mods.no_icon` o `mods.icon_unavailable` y la interfaz muestra un marcador.

## Alternativas consideradas

| Alternativa | Por qué no |
|---|---|
| Permitir `https://cdn.modrinth.com` en `img-src` de la política | Afloja la política; la interfaz podría cargar cualquier cosa de ese dominio y mandaría al CDN la IP y el momento de cada ícono sin que el núcleo lo controle. |
| Mandar a la interfaz la dirección y que ella la use por `fetch` | Rompe la regla de que la interfaz no habla con la red ni conoce direcciones. |
| Un protocolo propio de Tauri que sirva los íconos | Más superficie y más código por un beneficio que `data:` ya da; los íconos son de unos 10 a 30 KB. |
| No mostrar íconos | Se pierde mucho en una lista de mods; el costo de hacerlo bien es chico. |

## Consecuencias

- **Buenas:** la política de contenido no cambia; el único lugar que toca el CDN de íconos tiene tope de tamaño, tipo comprobado y caché; la interfaz no recibe direcciones que no necesita.
- **Costos o riesgos:** cada ícono nuevo es un comando más; una página de 20 resultados pide 20 íconos (al CDN, que no cuenta para el límite de la API). Un `data:` de 30 KB por ícono viaja una vez por pantalla.
- **Qué hay que hacer a partir de ahora:** la pantalla debe pedir los íconos de forma perezosa (`loading` al entrar en la vista) y mostrar el marcador al fallar. Una limpieza de la caché por antigüedad, a pedido, queda para más adelante (`docs/RENDIMIENTO.md` §5).
