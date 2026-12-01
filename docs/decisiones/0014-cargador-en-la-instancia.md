# 0014. El cargador de mods vive en la instancia: `instance.json` v3, perfil derivado y cliente compartido

- **Estado:** Aceptada
- **Fecha:** 2026-12-01

## Contexto

Hasta el H5, `Loader` solo tenía `Vanilla`. La historia E6-01 pide que una instancia use Fabric, y E9-02 que el launcher elija el cargador. Hay que decidir qué recuerda la instancia, cómo se llama lo que se juega, cuántas copias del cliente de Minecraft quedan en disco y cómo conviven las instancias ya creadas (versiones 1 y 2 de `instance.json`).

## Decisión

- **`Loader` es `Vanilla` o `Fabric { loader_version }`.** La instancia guarda la compilación del cargador (`"loader": { "type": "fabric", "version": "0.20.1" }`), no el perfil: el perfil se vuelve a pedir y se resuelve en memoria (decisión 0013). `LoaderVersion` es un tipo validado: de 1 a 32 caracteres, letras, dígitos, `.`, `+` y `_`, empezando con letra o dígito. **No acepta `-`.**
- **El perfil se llama `fabric-loader-<compilación>-<minecraft>`**, igual que el launcher oficial, y el nombre se deriva de la instancia (`Instance::launch_version`). Como el nombre de Minecraft puede tener guiones (`26.4-pre-2`) y el de la compilación no, el nombre se puede leer de vuelta sin ambigüedad (`LoaderKind::parse_profile_id`): eso es lo que permite que `LoaderProfiles` (una `VersionSource` que envuelve a otra) reconozca un perfil por su id y le pida el JSON al cargador, y deje pasar todo lo demás a Mojang.
- **`instance.json` sube a la versión 3.** El único cambio es que `loader` admite `fabric`. La migración de la 2 a la 3 no toca ningún campo (solo el número) y la de la 1 a la 2 sigue igual. Las instancias de las versiones 1 y 2 cargan sin perder nada; se reescriben en la 3 la próxima vez que se guardan. Un launcher anterior ve un archivo de la versión 3 como "de un launcher más nuevo" y no lo pisa, así no pierde un cargador que no entiende.
- **El cliente de Minecraft se comparte con la versión base.** Un perfil no trae cliente propio: lo hereda. La versión resuelta recuerda quién lo tiene (`client_version`; en `VersionDetails`, `client_owner`, que llena la fusión por herencia) y el plan y el classpath usan `shared/versions/<base>/<base>.jar`. Una instancia de Fabric y una vanilla de la misma versión usan el mismo archivo (unos 25 MB menos por versión), y el Fabric no baja nada si la vanilla ya está. Los *natives* siguen en `shared/versions/<id del perfil>/natives`, por perfil: hasta 1.18 son archivos propios que dos juegos de la misma versión no podrían compartir abiertos a la vez (límite conocido de la sección 13).
- **Qué tipo de cargador se elige** lo decide una regla pura (`choose_loader`): sin mods, `Vanilla`; con mods, el primero de `LoaderKind::MODDED` (hoy solo Fabric) que soporte la versión; si el jugador nombra uno, ese. Si ninguno la soporta, `NoLoaderForVersion` (`loader.unsupported_version`). El caso de uso `ResolveLoader` pregunta al servicio solo cuando hay mods y elige la última compilación marcada estable; sin ninguna estable, `loader.no_stable_build`.
- **El puerto se llama `ModLoaderInstaller`**, el nombre que ya preveía `ARQUITECTURA.md`, pero no ejecuta nada: devuelve compilaciones, versiones soportadas y el perfil. Instalar es lo de siempre (los archivos del perfil van por el `Downloader`). Agregar otro cargador es implementar el puerto, sumar su `LoaderKind` y componerlo en la raíz.
- **La CLI** juega `--loader vanilla|fabric` sobre una instancia con nombre implícito: `<versión>` sin cargador y `<versión>-fabric` con Fabric, así `play --version 1.20.1` nunca abre una instancia de Fabric por casualidad.

## Alternativas consideradas

| Alternativa | Por qué no |
|---|---|
| Guardar el id del perfil en la instancia | Duplica información que se deriva de la versión y la compilación, y deja estados inválidos (perfil de una versión, instancia de otra). |
| Un `instance.json` v2 con `loader: fabric` sin subir la versión | Un launcher anterior lo leería como dañado sin avisar que es de uno más nuevo, y podría reemplazarlo. |
| Dejar el cliente en la carpeta del perfil (como antes) | Una copia por perfil: decenas de MB repetidos y bajarlos otra vez aunque la versión base ya esté. |
| Permitir `-` en la compilación y probar ambos cortes al leer el id | Ambiguo, y un perfil mal leído pediría el perfil equivocado. |

## Consecuencias

- **Buenas:** renombrar, duplicar, reparar y borrar funcionan igual con una instancia de Fabric (duplicar copia `loader` y compilación; reparar revisa el perfil y todas sus librerías además de la versión base y Java). Las instancias viejas siguen cargando.
- **Costos o riesgos:** borrar una instancia no borra el perfil ni las librerías compartidas (no hay recolección de lo no usado todavía). Una instancia no cambia de compilación ni de cargador una vez creada.
- **Qué hay que hacer a partir de ahora:** la pantalla de nueva instancia debe usar `choose_loader`/`ResolveLoader` y no repetir la regla; el comando que liste los cargadores de una versión está descrito en el README de `src-tauri`.
