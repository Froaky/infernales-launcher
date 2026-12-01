# 0010. Un archivo de log por partida, rotado, acotado y sin secretos

- **Estado:** Aceptada
- **Fecha:** 2026-12-01

## Contexto

La historia E4-03 pide poder ver los logs del juego cuando algo falla, y archivos de log rotados. La consola de la app ya muestra las últimas 5.000 líneas, pero solo mientras la app sigue abierta y solo de esta sesión. Un log es lo que un jugador adjunta a un reporte de error: no puede llevar el token de la sesión ni dónde están sus carpetas personales. Además no puede crecer sin límite (un juego en un bucle de errores escribe sin parar) ni llenar el disco con partidas viejas.

## Decisión

- Cada partida escribe `instances/<id>/logs/infernales-AAAA-MM-DD_HH-MM-SS.log` con las mismas líneas que ve el jugador en la consola (ya decodificadas: los eventos XML de log4j de las versiones viejas salen como `[INFO] mensaje`), más dos líneas iniciales con la versión del launcher, la de Minecraft, la memoria y los argumentos extra de la JVM. La carpeta `logs` está al lado de `game`, no adentro: duplicar una instancia no copia sus logs.
- La fecha del nombre es la del inicio de la partida **en UTC**: el dominio no conoce zonas horarias y agregar una base de datos de zonas por un nombre de archivo no vale su peso. Dos partidas que empiezan en el mismo segundo agregan `-2`, `-3`… (`create_new`, sin pisar nada).
- Rotación: al crear un archivo se borran los más viejos hasta dejar los **10** últimos, el nuevo incluido. Solo se consideran nombres que el launcher mismo escribe, con el patrón exacto; un `latest.log` o un archivo del jugador nunca se toca, y un enlace con ese nombre se ignora.
- Escritura acotada: cada línea ya llega cortada a 16 KB; cada archivo recibe **8 MiB** como máximo. Al pasarlo se escribe una última línea que lo avisa y no se guarda nada más.
- Sin secretos ni rutas personales: antes de escribir, una regla pura de dominio (`Redactor`) reemplaza el token de la sesión por `<hidden>` y la carpeta del usuario (`%USERPROFILE%`, `$HOME`) por `<home>`, salvo lo que está dentro de la carpeta de datos del launcher, que ya aparece en todos los mensajes del juego. Se compara sin distinguir mayúsculas y con las dos barras. Un token de menos de 8 caracteres no se oculta: el de una cuenta sin conexión es `0` y reemplazarlo rompería el log sin proteger nada.
- Un fallo del log nunca llega al juego: si no se puede crear el archivo, se juega igual; si falla una escritura, el archivo queda como está.
- El puerto `GameLogStore` entrega un `Box<dyn LogWriter>`: es uno de los casos donde la implementación se elige en tiempo de ejecución (puede no haber archivo). Tiene una batería de contrato que corren el adaptador de disco y la falsificación en memoria.

## Alternativas consideradas

| Alternativa | Por qué no |
|---|---|
| Un solo archivo por instancia que se va rotando por tamaño | Mezcla partidas; el jugador quiere "la partida que falló". |
| Hora local en el nombre | Necesita la zona horaria del sistema: una dependencia o `unsafe` para un nombre de archivo. |
| Guardar el log sin redactar y pedirle al jugador que lo revise | Un token en un reporte público es un daño que no se deshace. |
| Un tipo genérico más en `RunningGame` para el escritor | Contagia a la CLI y a la app; el objeto de trait cuesta una indirección por línea, nada frente a la entrada y salida. |

## Consecuencias

- **Buenas:** los logs sobreviven a la app, se pueden abrir desde la carpeta (`open_instance_folder` con `logs`), no crecen sin límite y son seguros de compartir.
- **Costos o riesgos:** hasta 10 × 8 MiB por instancia en el peor caso. El nombre en UTC puede diferir de la hora del reloj del jugador. La redacción es por coincidencia de texto: un secreto que el juego imprima transformado (por ejemplo en base64) no se detecta; el launcher nunca le pasa al juego un secreto real mientras solo existan cuentas sin conexión.
- **Qué hay que hacer a partir de ahora:** cuando haya cuentas de Microsoft, pasar cada token real a `Redactor::new` (hoy se pasa el de la cuenta sin conexión).
