# 0020. Primer uso en dos clics: crear y jugar en una sola pantalla

- **Estado:** Aceptada (2026-12-01, implementada en la rama `feat/h6-ui`)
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

Reducir el recorrido a **dos clics** sin quitar nada de lo que se puede elegir:

1. **Una sola pantalla, «Nueva instancia», en lugar de tres pasos.** Arriba, «¿Qué querés jugar?» con las tres opciones a la vista; después la versión, el nombre y, dentro de «Avanzado» (cerrado), la memoria. Todo viene elegido: la primera estable, «Mi mundo» y la memoria recomendada. El botón es **«Crear y jugar»**: crea la instancia y empieza a jugar.
2. **El nombre de jugador se pide en esa misma pantalla cuando todavía no hay cuenta**, como un campo más (escribirlo no cuenta como clic). Se guarda antes de crear y no hay diálogo aparte. Sus errores, los de la memoria y los del nombre de la instancia salen en esta pantalla, junto a su campo; si el de la memoria está dentro de «Avanzado», el panel se abre solo.
3. **Cuando hay mods, el paso «¿Qué querés jugar?» no desaparece ni estorba.** Se evaluó saltarlo mientras hubiera una sola opción (como proponía la primera versión de este documento), pero con «Con mods» disponible ya no hay una sola. Se resolvió así: el camino rápido es **«Minecraft normal», elegido de antemano**, y «Con mods» y «Un pack listo» están **en la misma pantalla**, como opciones visibles que se cambian con un solo gesto (las flechas del teclado o un clic) y **sin pasos de por medio**. Quien solo quiere jugar no toca nada; quien quiere mods lo elige ahí mismo, y el botón pasa a decir **«Crear y elegir mods»**: crea la instancia (con el cargador elegido por Infernales, «Elegí por mí») y abre la pestaña Mods en «¿Qué querés lograr?». No se arranca el juego, porque sin mods la persona todavía no tiene lo que vino a buscar. «Un pack listo» sigue como «Pronto».
4. **Si la versión elegida no tiene cargador de mods**, la pantalla lo dice con el mensaje traducido de siempre y ofrece usar la última estable en un clic; no se crea nada a medias.

Recorrido resultante: **«Crear instancia» → (escribir el nombre de jugador) → «Crear y jugar»**: 2 clics. La segunda instancia y las siguientes: «Nueva instancia» → «Crear y jugar» (2), y «Jugar» a secas en las ya creadas (1). Con mods: «Crear instancia» → «Con mods» → «Crear y elegir mods», y ya está en el asistente de recetas (3 clics, sin contar el criterio del primer juego, que es el recorrido de arriba).

## Alternativas consideradas

| Alternativa | Por qué no |
|---|---|
| Dejar el asistente y hacer que «Crear instancia» empiece a jugar | Baja a 5 clics: no alcanza el criterio. |
| Solo saltar el paso 1 | Baja a 5 clics. |
| Crear una instancia automática en el primer arranque, sin pantalla | Elige por la persona una versión y descarga cientos de MB sin pedirlo; choca con «solo se conecta cuando vos lo pedís». |
| Pedir el nombre de jugador al abrir la app por primera vez | Es un clic más antes de saber qué hace la app. |

## Consecuencias

- **Buenas:** cumple el criterio del plan; el primer minuto de uso es una pantalla; el diálogo de cuenta deja de interrumpir el «Jugar».
- **Costos o riesgos:** cambió el asistente (tres pasos a uno), las pruebas de `new-instance` y los scripts de `scripts/matrix/` (que ahora crean la instancia con la pantalla única, que ya empieza a jugar). La pantalla es más alta que un paso; en una ventana baja, los botones quedan fijos abajo y el resto se desplaza. Una persona que crea una instancia solo para configurarla antes de jugar ahora la ve arrancar: puede cerrar el juego, o crear con mods, que no arranca.
- **Medición:** `node scripts/matrix-first-use.mjs --exe <app>` cuenta los clics con una carpeta de datos vacía; el resultado está en `docs/PRUEBAS-MANUALES.md`.
