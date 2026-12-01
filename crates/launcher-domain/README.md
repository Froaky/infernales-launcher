# launcher-domain

Las reglas puras de Infernales: la capa más interna. No hace entrada ni salida, no usa `async`, no lee la hora y no depende de ningún otro crate del repositorio (`serde` y `thiserror` son lo único permitido).

Qué tiene:

- Versiones de Minecraft: modelo, reglas por sistema, herencia de perfiles (`version`).
- Plan de instalación y disposición de carpetas, con rutas siempre saneadas (`install`, `relative_path`).
- Lanzamiento: comando completo, memoria, argumentos de JVM extra, ventana y consejo de memoria según el equipo (`launch`).
- Instancias y sus ajustes (`instance`), cuenta sin conexión (`account`), ajustes del launcher (`settings`).
- Mi PC: el perfil del equipo con todo opcional y la tabla pública de familias de GPU (`hardware`), y las reglas deterministas que lo califican y recomiendan una configuración con su motivo como clave de traducción (`tuning`).
- Salida del juego legible, nombres y rotación de los logs, y redacción de secretos (`game_output`, `game_log_file`, `log_redaction`).

Qué NO es: no sabe cómo se baja un archivo, se lee un disco o se abre un proceso; eso son puertos en `launcher-app` y adaptadores en `launcher-infra`. Detalle en [`docs/ARQUITECTURA.md`](../../docs/ARQUITECTURA.md).
