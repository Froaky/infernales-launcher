# 0006. Permitir `launcher.mojang.com`

- **Estado:** Aceptada
- **Fecha:** 2026-11-30

## Contexto

El JSON de las versiones viejas publica algunos archivos en `launcher.mojang.com`, un dominio de Mojang que no estaba en la lista cerrada (`AllowedHosts`). Por ejemplo, la 1.7.10 baja de ahí su `client.jar` y su configuración de logging (`client-1.7.xml`). Las versiones modernas usan `piston-data.mojang.com`. Sin este dominio, el instalador rechaza esos archivos con `HostNotAllowed` y las versiones viejas no se pueden instalar.

## Decisión

Se suma `launcher.mojang.com` a `OFFICIAL_HOSTS`. Es un dominio oficial de Mojang, igual que los que ya estaban. La regla de coincidencia no cambia: es exacta y no habilita subdominios, así que `evil.launcher.mojang.com` sigue rechazado. Como todo archivo, lo que se baja de ahí se verifica con el SHA-1 que publica el JSON de la versión.

## Alternativas consideradas

| Alternativa | Por qué no |
|---|---|
| Reescribir esas URLs hacia `piston-data.mojang.com` | Depende de un detalle interno de los servidores de Mojang que no está documentado y puede cambiar. |
| Permitir cualquier subdominio de `mojang.com` | Abre la lista más de lo necesario; la regla es nombrar cada dominio. |
| No soportar versiones viejas | Es una limitación real de producto: la 1.7.10 y otras siguen siendo muy jugadas. |

## Consecuencias

- **Buenas:** las versiones viejas que publican archivos en ese dominio (como la 1.7.10) se pueden instalar.
- **Costos o riesgos:** un dominio más en la lista cerrada, de Mojang y con verificación por hash.
- **Qué hay que hacer a partir de ahora:** la lista del `README.md` y la de `docs/PLANIFICACION.md` §8 ya lo incluyen. Falta actualizar la lista de dominios del sitio (`site/src/i18n/es.json` y `en.json`) y de las maquetas de `design/`.
