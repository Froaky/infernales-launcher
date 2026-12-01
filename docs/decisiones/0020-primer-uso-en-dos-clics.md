# 0020. Primer uso en dos clics: crear y jugar en una sola pantalla

- **Estado:** Propuesta
- **Fecha:** 2026-12-01

## Contexto

El plan pide que una persona que abre Infernales por primera vez llegue al juego con **menos de 3 clics**, sin contar escribir el nombre. Se midió con la app instalada (versión 0.1.0 de `release.yml`) y una carpeta de datos vacía, manejando la interfaz como lo haría una persona (`scripts/matrix/`): son **6 clics**.

| # | Clic | Qué pasa |
|---|---|---|
| 1 | «Crear instancia» (pantalla vacía) | Abre el asistente. |
| 2 | «Siguiente» (paso 1: «¿Qué querés jugar?») | Solo existe «Minecraft normal»: «Con mods» y «Un pack listo» dicen «Pronto» y están desactivados. El paso no decide nada. |
| 3 | «Siguiente» (paso 2: versión) | La primera estable ya viene elegida. |
| 4 | «Crear instancia» (paso 3: nombre y memoria) | El nombre («Mi mundo») y la memoria recomendada ya vienen puestos. |
| 5 | «Jugar» | Pide el nombre de jugador en un diálogo nuevo. |
| 6 | «Guardar» (nombre de jugador) | Recién ahí empieza a instalar. |

Cinco de los seis clics confirman valores que ya estaban bien. Ninguno es un error: es el recorrido pensado para cuando haya mods y packs.

## Decisión

Propuesta, para que la decida quien lleva la interfaz. Reducir el recorrido a **dos clics** sin quitar nada de lo que se podrá elegir:

1. **El paso «¿Qué querés jugar?» solo aparece si hay más de una opción disponible.** Hoy hay una: se salta (clic 2 menos). Cuando los mods estén listos reaparece solo, sin cambiar el asistente.
2. **Versión, nombre y memoria en una sola pantalla**, con la primera estable elegida, «Mi mundo» como nombre y la memoria recomendada dentro de «Avanzado» (cerrado). El botón es **«Crear y jugar»**: crea la instancia y empieza a jugar (clics 3, 4 y 5 en uno).
3. **El nombre de jugador se pide en esa misma pantalla cuando todavía no hay cuenta**, como un campo más (escribirlo no cuenta como clic). Se guarda al crear y no hay diálogo aparte (clic 6 menos).

Recorrido resultante: **«Crear instancia» → (escribir el nombre de jugador) → «Crear y jugar»**: 2 clics. La segunda instancia y las siguientes: «Nueva instancia» → «Crear y jugar» (2), y «Jugar» a secas en las ya creadas (1).

## Alternativas consideradas

| Alternativa | Por qué no |
|---|---|
| Dejar el asistente y hacer que «Crear instancia» empiece a jugar | Baja a 5 clics: no alcanza el criterio. |
| Solo saltar el paso 1 | Baja a 5 clics. |
| Crear una instancia automática en el primer arranque, sin pantalla | Elige por la persona una versión y descarga cientos de MB sin pedirlo; choca con «solo se conecta cuando vos lo pedís». |
| Pedir el nombre de jugador al abrir la app por primera vez | Es un clic más antes de saber qué hace la app. |

## Consecuencias

- **Buenas:** cumple el criterio del plan; el primer minuto de uso es una pantalla; el diálogo de cuenta deja de interrumpir el «Jugar».
- **Costos o riesgos:** cambia el asistente (tres pasos a uno) y las pruebas de `new-instance`; textos nuevos en `es.json`/`en.json`; hay que cuidar que el campo de memoria siga validando igual y que el error de un nombre de jugador inválido aparezca en esa pantalla. Quien trabaje los mods debe saber que el paso 1 vuelve a mostrarse cuando haya otra opción.
- **Qué hay que hacer a partir de ahora:** si se acepta, cambiar el estado a «Aceptada», implementarlo en `app/ui/src/features/new-instance` y `account`, y repetir la medición con `scripts/matrix/` (el script cuenta los clics).
