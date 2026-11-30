# Política de seguridad

## Cómo reportar una vulnerabilidad

**No abras un issue público.** Usá el reporte privado de GitHub: pestaña *Security* del repositorio, *Report a vulnerability* (se habilita al publicar el repositorio).

Incluí qué versión usás, los pasos para reproducirlo y el impacto que le ves. Respondemos en un plazo razonable y coordinamos con quien reporta la fecha de publicación de la corrección. Se agradece el reporte en español o en inglés.

Versiones con soporte: solo la última publicada (el proyecto todavía no tiene versiones).

## Qué hace Infernales por tu seguridad

- Contacta **solo** una lista cerrada de dominios (ver el README). Cualquier otro host se rechaza.
- **Verifica por hash** todo archivo descargado antes de usarlo.
- Sanea las rutas que vienen de datos remotos (prohíbe `..` y rutas absolutas).
- Lanza procesos con argumentos en arreglo, sin pasar por una shell.
- No tiene telemetría. La información del hardware no sale de la PC.
- Los tokens de la cuenta Microsoft (opcional) se guardan en el llavero del sistema, no en archivos.
- Las versiones se publican solo desde GitHub Actions, con sumas SHA256.

## Qué NO hace

- No te protege de un mod malicioso: un mod es código que corre con tus permisos. Instalá solo mods de fuentes que conozcas.
- No es un antivirus ni un sandbox para el juego o los mods.
- No garantiza la autenticidad de lo que Mojang, Fabric o Modrinth publican; verifica que el archivo sea el que el servicio declaró, no que el servicio sea confiable.
- No se hace responsable de cuentas robadas por software ajeno o por contraseñas reutilizadas.
