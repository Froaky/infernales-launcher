# Publicar una release

Nota para quien publica (hoy, Mateo). Explica qué hace sola la integración continua y cuáles son los pocos pasos que tocan a una persona. Cómo se comprueba lo publicado: [`VERIFICAR-RELEASE.md`](VERIFICAR-RELEASE.md). Cómo se firmará: [`FIRMA-DE-CODIGO.md`](FIRMA-DE-CODIGO.md).

## Qué pasa solo

1. Alguien sube la etiqueta `vX.Y.Z` (por ejemplo `v0.5.0`) a un commit de `main` cuya integración continua esté en verde. La etiqueta tiene que coincidir con la versión de `app/src-tauri/tauri.conf.json` y de `Cargo.toml`.
2. `release.yml` arranca con ese *push* de etiqueta, **una sola vez**, y:
   - comprueba que la etiqueta y las versiones coinciden y que `CHANGELOG.md` tiene la sección `## [X.Y.Z] - fecha` (si falta, falla en el primer minuto, antes de compilar);
   - compila el instalador de Windows, lo instala y lo desinstala en una máquina limpia (prueba de humo), y genera el SBOM;
   - calcula `SHA256SUMS` y la atestación de procedencia;
   - comprueba que el commit de la etiqueta está en `main`;
   - crea la release **en borrador y como prerelease**, con el instalador, `SHA256SUMS`, el SBOM y las notas. Las notas son la sección del `CHANGELOG.md` de esa versión más un bloque fijo (instalador sin firmar, cómo verificarlo, requisitos), en español y en inglés (`scripts/release-notes.mjs`).
3. **No publica nada.** Un borrador solo lo ve quien tiene permiso de escritura en el repositorio.

## Qué le toca a una persona

1. 👤 **Una sola vez: activar la autenticación en dos pasos en GitHub** (cuenta `Froaky`): *Settings* → *Password and authentication* → *Two-factor authentication*. SignPath la exige a todo el equipo.
2. 👤 **Una sola vez: activar el reporte privado de vulnerabilidades**: en el repositorio, *Settings* → *Code security* → *Private vulnerability reporting* → *Enable*. `SECURITY.md` manda a la gente a ese botón y hoy está apagado.
3. 👤 **Revisar el borrador**: en <https://github.com/Froaky/infernales-launcher/releases> aparece "Infernales X.Y.Z" con la etiqueta *Draft*. Mirá que tenga los tres archivos (`Infernales_X.Y.Z_x64-setup.exe`, `SHA256SUMS` y `Infernales_X.Y.Z_sbom.cdx.json`; el *Source code* en zip y tar.gz lo agrega GitHub solo), que diga *Pre-release* y que las notas se lean bien. Si querés, bajá el instalador y verificalo como dice `VERIFICAR-RELEASE.md` (la corrida ya lo hizo y lo probó antes de crear el borrador).
4. 👤 **Publicar**: *Edit* (el lápiz) → dejá marcada *Set as a pre-release* y **desmarcada** *Set as the latest release* → *Publish release*.

Eso es todo. Publicar el borrador **no vuelve a ejecutar nada**: la etiqueta ya existe, así que GitHub no recibe una etiqueta nueva y `release.yml` no arranca de nuevo.

## Si algo no sale como se espera

- **El borrador tiene algo mal (notas, archivos):** no lo publiques. Borrá el borrador (*Delete*), borrá la etiqueta y volvé a cortar desde un commit corregido:

  ```powershell
  git push origin --delete vX.Y.Z
  git tag -d vX.Y.Z
  ```

  Después se sube de nuevo la etiqueta. **Una etiqueta se puede reutilizar mientras la release sea un borrador;** una vez publicada, no: se corrige con una versión nueva (`X.Y.Z+1`).
- **`release.yml` falla:** no se crea ningún borrador. Se arregla en `main` y se vuelve a cortar la etiqueta como arriba. Un fallo de la prueba de humo o de la atestación detiene el release a propósito.
- **Se vuelve a correr el trabajo "Draft prerelease" o el flujo entero con el borrador ya creado:** no duplica nada ni toca el borrador que estás revisando: avisa en el resumen de la corrida que la release ya existe y termina bien. Si querés reconstruirla, borrá el borrador y la etiqueta primero.
- **Disparo manual** (*Actions* → *Release* → *Run workflow*): sin tildar *publish* solo compila y guarda los archivos como artefactos de la corrida (sirve para probar). Con *publish* tildado, desde `main`, crea además el borrador con la etiqueta `vX.Y.Z` todavía inexistente; al publicarlo, GitHub **crea** la etiqueta y eso arranca `release.yml` una vez más. Esa segunda corrida ve que la release ya existe y no hace nada, pero gasta minutos de compilación: **por eso lo normal es cortar con la etiqueta**, no a mano.

## Después de publicar la primera versión

1. 👤 Aplicar a SignPath Foundation en <https://signpath.org/apply> con el enlace del repositorio y de la release publicada; el resto está en [`FIRMA-DE-CODIGO.md`](FIRMA-DE-CODIGO.md), sección 7. Mientras no aprueben, la web solo dice que la firma está pendiente: **no** agregues la atribución a SignPath hasta tener la aprobación.
2. La **web** (`site/`) está publicada en GitHub Pages: <https://froaky.github.io/infernales-launcher/>. Se vuelve a publicar sola al publicar, editar o borrar una release (`pages.yml`): su botón de descarga baja directo el instalador de la release más nueva, prerelease incluida, y muestra su SHA256; no hay que tocar nada. Si más adelante se compra un dominio, se agrega `site/public/CNAME` y se cargan las variables del repositorio `SITE_ORIGIN` y `SITE_BASE` (detalle en `site/README.md`).
3. Pasos siguientes opcionales: avisar en los foros del juego y pedir a los antivirus que revisen falsos positivos si aparecen.
