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
- No tiene telemetría. La información del hardware no sale de la PC (ver "Mi PC" más abajo).
- Los tokens de la cuenta Microsoft (opcional) se guardan en el llavero del sistema, no en archivos.
- Las versiones se publican solo desde GitHub Actions, con sumas SHA256.

## Mi PC: la información del hardware no sale de tu PC

"Mi PC" lee tu procesador, tu placa de video y tu memoria para recomendarte una configuración. Esa información:

- Se lee **a pedido** (cuando abrís la pantalla), de forma **local y de solo lectura**: se consultan el registro de Windows, `/proc`, `lspci` o `system_profiler`, llamados por ruta absoluta y con los argumentos en un arreglo, sin shell. No se escribe nada en el sistema.
- **No usa la red.** Los módulos que la leen, la guardan y editan los archivos del juego no tienen acceso al código de red del programa, y una prueba automática lo vigila (`the_hardware_modules_cannot_reach_the_network`). La tabla de placas de video es un dato del repositorio, no un servicio: no se consulta nada en línea.
- **No se envía ni se registra.** No hay telemetría, y los registros no incluyen datos del equipo.
- Solo se guarda lo que **vos corregís a mano** (`hardware.json`, en tu carpeta de datos). Podés borrarlo cuando quieras.
- Al aplicar una configuración, Infernales cambia **solo la instancia que elegís** y **solo las filas que tildás**, después de guardar una copia exacta de su `options.txt` y su `instance.json` (`instances/<id>/tuning-backups/`) para poder deshacerlo. Los mods de rendimiento nunca se instalan sin que veas el resumen y confirmes.

## Mods: código de terceros que corre con tus permisos

Un mod es un programa Java que el juego ejecuta con **todos tus permisos**: puede leer y borrar tus archivos, usar tu red y tu cuenta. Infernales instala mods de Modrinth, así que acá está, sin adornos, qué comprueba y qué no.

**Lo que Infernales comprueba:**

- Cada mod se baja de `cdn.modrinth.com`, por HTTPS, y se **verifica contra el SHA-512 y el tamaño** que publica Modrinth antes de que el juego lo vea. Un archivo que no coincide se descarta; uno sin SHA-512 publicado no se ofrece. Un servidor que mande bytes de más se corta en el acto.
- La interfaz **nunca manda direcciones, nombres de archivo ni hashes**: solo ids de instancia, proyecto o receta. El núcleo vuelve a pedir y a resolver todo a Modrinth cada vez.
- Antes de instalar se muestra **qué se va a instalar y por qué** (cada mod, sus dependencias requeridas y quién las pidió). Un mod que declara ser **incompatible** con otro que ya está o que viene en el mismo pedido **no se instala**: se informa.
- La instalación es **todo o nada**: se baja y verifica todo en una carpeta de paso fuera del juego y recién después se mueve a `game/mods`. Una cancelación, un corte o un hash que no coincide no dejan nada a medias.
- El **nombre del archivo** que sugiere Modrinth nunca se usa tal cual: solo `.jar`, sin separadores de ruta ni `..`, sin nombres reservados de Windows, con topes de longitud (100 caracteres), de tamaño (128 MiB por archivo, 512 MiB por pedido) y de cantidad (48 mods).
- **Nada se abre ni se ejecuta** al instalar: un jar se baja, se hashea, se mueve y se borra.
- Los `.jar` que pusiste vos en la carpeta de mods se listan como "externos" y **Infernales nunca los toca**.
- No se contacta ningún dominio fuera de la lista cerrada, y el contenido de la ventana no puede cargar nada de afuera (los íconos de los mods los baja el núcleo, con tope de tamaño y tipo de imagen comprobado, y llegan como `data:`).

**Lo que Infernales NO puede comprobar:**

- **Que un mod sea seguro.** Modrinth revisa lo que se publica, pero ni Modrinth ni Infernales leen el código. Un autor, o alguien que le robe la cuenta, puede publicar una versión maliciosa con un SHA-512 perfectamente válido: el hash prueba que el archivo es el que el servicio declaró, no que sea bueno.
- **Que las dependencias sean las que querías.** Se instalan las que el autor declara como requeridas, con la versión que fijó o la más reciente estable; son código de terceros igual que el mod.
- **Que el servicio no esté comprometido.** Si alguien controla `api.modrinth.com` o `cdn.modrinth.com` (o la conexión TLS), controla los hashes que se comparan.
- **Qué hace un mod una vez dentro del juego.** No hay sandbox ni permisos por mod.

Qué hacer: instalá mods de autores que conozcas y con muchas descargas, desconfiá de los que prometen demasiado, mantené los mods al día (las versiones nuevas corrigen fallos) y no reutilices en el juego la contraseña de nada importante.

## Qué NO hace

- No te protege de un mod malicioso: un mod es código que corre con tus permisos (ver arriba lo que sí comprueba).
- No es un antivirus ni un sandbox para el juego o los mods.
- No garantiza la autenticidad de lo que Mojang, Fabric o Modrinth publican; verifica que el archivo sea el que el servicio declaró, no que el servicio sea confiable.
- No se hace responsable de cuentas robadas por software ajeno o por contraseñas reutilizadas.
