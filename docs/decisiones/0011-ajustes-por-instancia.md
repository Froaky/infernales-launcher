# 0011. Ajustes por instancia: argumentos de JVM, ventana, `instance.json` v2 y operaciones

- **Estado:** Aceptada
- **Fecha:** 2026-12-01

## Contexto

Las historias E4-04 y E5-02 piden configurar memoria y argumentos de la JVM por instancia, y renombrar, duplicar y abrir la carpeta de una instancia. Hay que decidir cómo se guardan, qué se acepta y cómo conviven con las instancias ya creadas (`schema_version` 1).

## Decisión

- **Argumentos de JVM como lista**, no como un texto que se parte después (`JvmArguments`): un argumento con un espacio adentro (`-Dnombre=a b`) sigue siendo uno. Se aceptan hasta 32 argumentos de hasta 256 caracteres, sin vacíos y sin caracteres de control ni saltos de línea (se revisa antes de recortar espacios, así un salto final se rechaza en vez de perderse). Se rechaza todo argumento que empiece con `-Xmx` o `-Xms`: la memoria tiene su propio control y dos fuentes se pelearían. Van después de los argumentos de memoria y antes del de logging, así lo elegido por el jugador gana sobre los de la versión. No se pasan por la sustitución de `${variables}`: se entregan tal cual.
- **Ventana** (`DisplayMode`): `game_default`, `window` con ancho y alto (320 a 16.384 píxeles por lado) o `fullscreen`. Las versiones modernas ya traen `--width`/`--height` detrás de la característica `has_custom_resolution`; las viejas (`minecraftArguments`) no tienen características y ninguna versión tiene un argumento para pantalla completa, así que el lanzamiento agrega `--width/--height` o `--fullscreen` al final cuando la versión no los agregó. Nunca se repiten.
- **`instance.json` pasa a la versión 2** y agrega `jvm_arguments` (lista) y `display` (`{ "mode": ... }`). La migración de la versión 1 agrega los valores por defecto (sin argumentos, ventana del juego) y no toca nada más; el archivo se reescribe en la versión 2 la próxima vez que se guarda. Un launcher viejo que lea un archivo de la versión 2 lo muestra como "de un launcher más nuevo" y no lo pisa: bajar de versión no destruye datos.
- **Cambios aplican al próximo arranque.** Cambiar ajustes, renombrar y duplicar reservan la instancia como mantenimiento: se niegan mientras instala, repara o juega (`operation.already_running` / `game.already_running`). Así no se pisa el `instance.json` que la partida reescribe al registrar la fecha de la última partida.
- **Duplicar** copia solo `instances/<id>/game` (mundos, opciones, capturas), no sigue enlaces simbólicos ni uniones (los deja afuera), y se arma en `instances/<nuevo>.copying/` para moverla entera al final: un fallo no deja una carpeta a medias donde el juego la usaría. El id nuevo nombra la carpeta; el nombre sigue siendo una etiqueta y puede repetirse. La copia corre en un hilo para trabajo bloqueante, no en el que atiende los otros comandos.
- **Abrir carpetas** solo acepta `game` o `logs` de una instancia que existe (una dañada también, para que el jugador pueda mirar qué le pasa). El adaptador recibe una `RelativePath`, que no puede salir de la carpeta de datos, y lanza `explorer.exe`, `open` o `xdg-open` con la ruta como único argumento, sin shell.
- **Reparar** (`repair_instance`) es `install_instance` con `Verification::Full`: verifica el SHA-1 de todo, incluido el runtime de Java, y baja de nuevo lo dañado. No toca la carpeta del juego.

## Alternativas consideradas

| Alternativa | Por qué no |
|---|---|
| Un texto de argumentos que se parte por espacios | Rompe los argumentos con espacios y deja pasar saltos de línea. |
| Permitir `-Xmx` en los argumentos y que gane el último | Dos controles para lo mismo y un conflicto silencioso. |
| Defaults con `#[serde(default)]` en lugar de migración | Funciona, pero la tabla de migraciones ya existe para esto y deja explícito qué trajo la versión 2. |
| Permitir cambios mientras se juega | Carrera con la escritura de la fecha de última partida, y los cambios igual no aplican hasta el próximo arranque. |
| Copiar siguiendo enlaces | Un enlace dentro de la carpeta de juego podría hacer leer o copiar cualquier otro lugar del disco. |

## Consecuencias

- **Buenas:** los ajustes son datos validados (tipos, no textos), las instancias viejas cargan sin perder nada y las operaciones destructivas o largas no se pisan con el juego.
- **Costos o riesgos:** un argumento de JVM válido para este launcher puede igual impedir que el juego arranque (el jugador lo eligió); el log de la partida lo muestra. Los enlaces simbólicos dentro de una instancia duplicada se pierden.
- **Qué hay que hacer a partir de ahora:** la pantalla de ajustes debe mostrar los límites que devuelve `instance_limits` y no repetirlos.
