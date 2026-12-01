# Firma de código

Cómo va a firmarse Infernales para que Windows no muestre "editor desconocido" y para que cualquiera pueda comprobar que el instalador sale del código publicado. La decisión está registrada en [`decisiones/0008-firma-de-codigo-con-signpath.md`](decisiones/0008-firma-de-codigo-con-signpath.md).

> **Estado (2026-12-01):** decidido usar **SignPath Foundation**. Todavía no se aplicó al programa ni hay nada firmado. Los textos de las secciones 4 y 5 son **borradores: no se publican en la web ni en el README hasta que SignPath apruebe el proyecto**.

## 1. Qué es y qué se obtiene

[SignPath Foundation](https://signpath.org) firma gratis, desde la integración continua, los programas de código abierto. El certificado está emitido a nombre de **SignPath Foundation**: en Windows el instalador aparece con ese editor, no con el de este proyecto. Es normal y es lo que da la reputación; lo que identifica al proyecto es el nombre del producto, que queda fijado en la firma.

La firma no reemplaza las otras garantías del proyecto: hashes SHA256 por release, atestación de procedencia de GitHub y SBOM (ver las historias E7-01 y E7-04 de `docs/PLANIFICACION.md`).

## 2. Condiciones de SignPath y cómo las cumple Infernales

Fuente: <https://signpath.org/terms>, leída el 2026-12-01. La página de condiciones figura como borrador y la aceptación es discrecional, así que hay que releerla al aplicar.

| Condición de SignPath | Estado en Infernales |
|---|---|
| Licencia de código abierto aprobada por la OSI, sin doble licencia comercial en ningún componente. | Cumple: GPL-3.0 y dependencias verificadas con `cargo deny`. |
| Sin código propietario (las bibliotecas del sistema sí valen). | Cumple. WebView2 y el runtime de Java los baja el usuario de Microsoft y de Mojang; no se redistribuyen. |
| Sin malware ni programas potencialmente no deseados; sin herramientas de hacking. | Cumple. Sin telemetría, sin publicidad, lista cerrada de dominios. |
| Proyecto mantenido. | Cumple: commits activos, CI en verde. |
| **Ya publicado en la forma que se va a firmar.** | **Falta:** publicar el 0.1 sin firmar como prerelease. |
| Funcionalidad descrita en la página de descarga. | Falta: la página de descarga (sitio y README de la release). |
| Compilación automática y verificable desde el código del repositorio. | Falta: `release.yml` (sesión de release). Nada se firma si no salió de ese flujo. |
| Cada release necesita **aprobación manual** para firmarse. | Se configura en SignPath: Mateo aprueba cada pedido. |
| Nombre y versión del producto fijados y **iguales en todas las compilaciones**. | Falta: verificación en CI de que la etiqueta, `tauri.conf.json` y `Cargo.toml` coinciden. |
| Datos enviados a otros sistemas descritos en una política de privacidad, visible al instalar y desactivable. | La política está en la sección 5. El launcher solo contacta la lista cerrada de dominios, siempre por un acto del usuario. |
| Avisar de cambios en la configuración del sistema; el instalador debe poder desinstalarse. | NSIS instala por usuario y trae desinstalador. |
| **Autenticación en dos pasos** de todo el equipo, en SignPath y en el repositorio. | Falta verificar en la cuenta de GitHub de Mateo. |
| Roles: autores, revisores y aprobadores. | Sección 3. |

Riesgo a tener presente: SignPath no está obligado a aceptar y no hay apelación. Las condiciones no hablan de juegos, pero un launcher "sin cuenta premium" puede mirarse con desconfianza. La respuesta es la transparencia: el README y la web dicen que no sirve para entrar a servidores premium y que no hay nada que evada la verificación de Mojang.

## 3. Equipo y roles

| Rol (SignPath) | Qué significa | Quién |
|---|---|---|
| Autor | Puede cambiar el código sin revisión extra. | Mateo (`Froaky`) |
| Revisor | Revisa todo cambio que llega de alguien que no es autor. | Mateo (`Froaky`) |
| Aprobador | Aprueba cada pedido de firma, uno por release. | Mateo (`Froaky`) |

Cuando entren colaboradores, se agregan aquí y en los grupos de permisos de SignPath antes de que puedan aprobar nada. Nadie aprueba una firma de un cambio que escribió sin que otra persona lo haya revisado, cuando haya más de una persona.

## 4. Política de firma (borrador; publicar solo tras la aprobación)

Va en el README, en la página de descarga y en cada release, bajo el título **Code signing policy**.

> **Code signing policy**
>
> Free code signing provided by [SignPath.io](https://about.signpath.io), certificate by [SignPath Foundation](https://signpath.org).
>
> - Only binaries built by this repository's GitHub Actions release workflow from the tagged source are signed. Nothing built elsewhere is ever submitted.
> - Every signing request needs the manual approval of a project approver.
> - Roles: authors, reviewers and approvers are listed in `docs/FIRMA-DE-CODIGO.md`. (Hasta que se traduzca ese documento, se enlaza a la versión en español.)
> - Each release publishes SHA256 sums and a build provenance attestation; see `docs/VERIFICAR-RELEASE.md`.
>
> Privacy policy: see below.

## 5. Política de privacidad (borrador; sirve aunque SignPath no apruebe)

> Infernales does not collect telemetry, does not show advertising and does not transfer any information to other networked systems unless specifically requested by the user or the person installing or operating it.
>
> Actions that the user starts contact only these services: Mojang (`piston-meta.mojang.com`, `piston-data.mojang.com`, `launchermeta.mojang.com`, `launcher.mojang.com`, `libraries.minecraft.net`, `resources.download.minecraft.net`), Fabric (`meta.fabricmc.net`, `maven.fabricmc.net`) and Modrinth (`api.modrinth.com`, `cdn.modrinth.com`). The list is closed and enforced in code. Their requests are subject to each service's own privacy policy.
>
> Hardware information read to recommend a configuration never leaves the computer. Account tokens, when a Microsoft account is used, are stored in the system keyring.
>
> The Windows installer may download Microsoft's WebView2 runtime if it is not installed. It can be uninstalled from Windows' installed apps list.

Los dominios de este texto tienen que coincidir siempre con `AllowedHosts::official()` y con la tabla del README: si cambia la lista, cambia la política en el mismo commit.

## 6. Cómo se firma una release

1. Se sube la etiqueta `vX.Y.Z`. Debe coincidir con la versión de `tauri.conf.json` y de `Cargo.toml` (lo verifica la CI).
2. `release.yml` compila el instalador NSIS en un ejecutor de GitHub, calcula los SHA256, genera el SBOM y la atestación de procedencia.
3. Un trabajo aparte envía el instalador a SignPath (`signpath/github-action-submit-signing-request`, fijada por SHA). SignPath comprueba contra GitHub que el artefacto sale de ese flujo y del repositorio (según su documentación; se confirma al configurar el proyecto).
4. El aprobador recibe el aviso, revisa y aprueba en SignPath.
5. El instalador firmado se adjunta a la release; los SHA256 y la atestación corresponden al archivo firmado.

Hasta que SignPath apruebe, el flujo publica el instalador **sin firmar**, y la release se marca así.

## 7. Pasos para ponerlo en marcha

Los marcados con 👤 los hace Mateo; no se pueden delegar.

1. 👤 Activar la autenticación en dos pasos en GitHub (cuenta `Froaky`) y comprobar que el repositorio la exige para colaboradores.
2. Sesión de release: `release.yml`, instalador NSIS, SHA256, SBOM, atestación y `docs/VERIFICAR-RELEASE.md`, todo sin firma.
3. 👤 Revisar y publicar el **0.1 como prerelease sin firmar** (lo pide la condición "ya publicado").
4. Escribir la página de descarga con la funcionalidad descrita y la política de privacidad (sección 5). La política de firma (sección 4) se publica recién con la aprobación; si SignPath pide verla al aplicar, se publica con la frase "Code signing is pending approval by SignPath Foundation" en lugar de la atribución, que sería falsa antes de tiempo.
5. 👤 Aplicar en <https://signpath.org/apply> con el enlace del repositorio y de la release 0.1. Aceptar los términos y crear la cuenta de SignPath con autenticación en dos pasos.
6. Con la aprobación: configurar en SignPath el proyecto, la política de firma con aprobación manual y la configuración del artefacto (instalador `.exe`), y agregar el trabajo de firma a `release.yml`.
7. Publicar la política de firma completa (sección 4), probar con una release candidata y verificar la firma en Windows (propiedades del archivo, pestaña *Firmas digitales*).

## 8. Si SignPath rechaza

La alternativa es un certificado de código abierto de **Certum** (unos €69 al año, a nombre de la persona). Exige una tarjeta o llave USB para firmar, así que firmaría Mateo a mano en su PC en lugar de la CI, y el editor mostrado sería su nombre. Hasta entonces, la defensa contra "editor desconocido" es la transparencia: hashes, atestación, CI público y reportar falsos positivos a los antivirus.
