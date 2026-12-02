# Infernales

**Un launcher de Minecraft Java liviano, de código abierto y sin telemetría.**

> **In short (English):** Infernales is a lightweight, open-source (GPL-3.0) launcher for Minecraft: Java Edition on Windows 10/11. It keeps several game *instances* side by side, downloads the game from Mojang's official servers (it does not include or redistribute it), verifies every file by hash, installs the Java each version needs, and plays with an offline (no-account) player name. It **cannot** join premium servers, there is no Microsoft sign-in yet, and it has no telemetry or ads. Version 0.5 is the first public prerelease; the installer is **not code-signed yet** (Windows will warn about an "unknown publisher"), so check the SHA256 and the build attestation: [`docs/VERIFICAR-RELEASE.md`](docs/VERIFICAR-RELEASE.md). Latest build: [Releases](https://github.com/Froaky/infernales-launcher/releases). The interface is in Spanish and English; most project documents are in Spanish.
>
> *Infernales is not an official Minecraft product; it is not approved by or associated with Mojang or Microsoft.*

🌐 **Web (descarga directa, preguntas frecuentes y privacidad):** <https://froaky.github.io/infernales-launcher/>

![La biblioteca de Infernales: una instancia con su panel de detalle (Jugar, consola, renombrar, duplicar, reparar)](docs/capturas/biblioteca.png)

## Qué es

Infernales abre Minecraft Java Edition. Cada **instancia** es una copia del juego con su propia versión, su carpeta, sus mundos y su configuración, y no se mezcla con las demás. El nombre viene de los Infernales de Güemes, los gauchos salteños de los ponchos rojos.

Lo que hace en la versión 0.5:

- Crea, renombra, duplica (con los mundos) y borra instancias.
- Instala cualquier versión de Minecraft Java **desde la 1.6** (estables, snapshots y antiguas). Para las anteriores a la 1.6 muestra un error claro.
- Baja el juego **de los servidores oficiales de Mojang**, comprueba el hash de cada archivo antes de usarlo y baja el Java que pide cada versión.
- Juega con una **cuenta sin conexión** (un nombre de jugador).
- Muestra el progreso por etapas, se puede cancelar, y tiene una **consola del juego** en vivo con "Copiar log".
- **Repara** una instancia: revisa todos los archivos y baja de nuevo solo lo dañado, sin tocar los mundos.
- Memoria, pantalla del juego y argumentos de Java **por instancia**, con la memoria recomendada para tu equipo.
- Idioma español o inglés y qué hace la ventana al abrir el juego (dejarla, minimizarla o cerrarla para ahorrar memoria).

## Qué NO es

- **No sirve para entrar a servidores premium.** Una cuenta sin conexión no pasa la verificación de Mojang, y Infernales no tiene nada que la evada. El inicio de sesión con Microsoft todavía no está.
- **No incluye ni distribuye Minecraft.** Todo lo baja tu PC desde los servidores de Mojang. Si podés, comprá el juego.
- No es un producto oficial de Minecraft (ver el aviso abajo), no tiene mods, servidores ni configuración automática de tu PC todavía: en la app esas pestañas figuran como "Pronto".
- No es un antivirus ni un sandbox: ver [`SECURITY.md`](SECURITY.md).

## Instalar (Windows 10 u 11, 64 bits)

1. Bajá el instalador `Infernales_X.Y.Z_x64-setup.exe` y el archivo `SHA256SUMS` desde [Releases](https://github.com/Froaky/infernales-launcher/releases). Pesa unos 2 MB.
2. **Comprobá que es el original** antes de abrirlo ([guía paso a paso](docs/VERIFICAR-RELEASE.md)):

   ```powershell
   Get-FileHash .\Infernales_0.6.0_x64-setup.exe -Algorithm SHA256
   gh attestation verify .\Infernales_0.6.0_x64-setup.exe --repo Froaky/infernales-launcher --signer-workflow Froaky/infernales-launcher/.github/workflows/release.yml
   ```

   El primer comando tiene que dar el mismo hash que figura en `SHA256SUMS`; el segundo (necesita la [CLI de GitHub](https://cli.github.com/)) prueba que lo compiló el flujo de este repositorio.
3. Ejecutá el instalador. **Mientras la firma de código no esté lista, Windows va a avisar de un "editor desconocido"** (SmartScreen: *Más información* → *Ejecutar de todas formas*). Es lo esperado: el instalador todavía no está firmado y por eso los pasos 1 y 2 son tu garantía.
4. Se instala solo para tu usuario, sin permisos de administrador. Si falta el componente WebView2 de Microsoft (Windows 10 y 11 actualizados ya lo traen), el instalador lo baja de Microsoft.

Hace falta conexión a internet para bajar el juego la primera vez que instalás una versión.

### Dónde guarda sus datos

En `%APPDATA%\Infernales`: instancias y mundos, versiones y Java descargados, y los ajustes (`settings.json`) y la cuenta elegida (`accounts.json`, sin ningún token). La variable de entorno `INFERNALES_DATA_DIR` (ruta absoluta) cambia esa carpeta.

### Desinstalar

*Configuración de Windows* → *Aplicaciones* → *Aplicaciones instaladas* → Infernales → *Desinstalar*. **No borra tus datos** (mundos incluidos): para eliminarlos del todo, borrá además `%APPDATA%\Infernales`. WebView2 es un componente de Microsoft y queda instalado.

## Con quién habla Infernales

Solo con esta lista cerrada de dominios (`AllowedHosts`), y únicamente cuando vos pedís algo (por ejemplo, instalar una versión). Cualquier otro host se rechaza, también cuando un sitio permitido redirige a uno que no lo está. **No hay telemetría ni publicidad.** La información de tu equipo que se lee para recomendar la memoria no sale de la PC.

| Dominio | Para qué |
|---|---|
| `piston-meta.mojang.com` | Manifiestos de versiones de Minecraft |
| `piston-data.mojang.com` | Archivos del juego (cliente, assets) |
| `launchermeta.mojang.com` | Metadatos de versiones |
| `launcher.mojang.com` | Cliente y configuración de logging de versiones viejas (por ejemplo 1.7.10) |
| `libraries.minecraft.net` | Bibliotecas del juego |
| `resources.download.minecraft.net` | Recursos (sonidos, idiomas) |
| `meta.fabricmc.net` | Metadatos del cargador Fabric (todavía sin pantallas) |
| `maven.fabricmc.net` | Bibliotecas de Fabric (todavía sin pantallas) |
| `api.modrinth.com` | Búsqueda de mods (todavía sin pantallas) |
| `cdn.modrinth.com` | Descarga de mods e imágenes (todavía sin pantallas) |

Agregar un dominio requiere una decisión registrada y actualizar esta lista, la política de privacidad y la web. Más detalles en [`SECURITY.md`](SECURITY.md).

![Ajustes: idioma, qué hace la ventana al abrir el juego y la lista de dominios (interfaz en inglés)](docs/capturas/ajustes-en.png)

## Compilar desde el código

Necesitás [Rust](https://rustup.rs/) (con `rustfmt` y `clippy`) y Node 24. En Windows también las herramientas de compilación de C++ de Visual Studio.

```powershell
npm --prefix app/ui ci
cd app
npm run tauri -- build -- --locked   # deja el instalador en target/release/bundle/nsis
```

Para trabajar en el código, con [`just`](https://just.systems/) (`just setup` explica qué herramientas hacen falta):

| Comando | Qué hace |
|---|---|
| `just dev` | Abre la app en modo desarrollo (necesita `cargo install tauri-cli --version "^2"`). |
| `just test` | Todas las pruebas. |
| `just check` | Formato, clippy, pruebas, capas, traducciones, `cargo deny`, dependencias sin usar y tamaños. Es el criterio de "listo". |
| `just fmt` | Formatea. |
| `just size` | Mide contra los presupuestos de tamaño. |

La arquitectura (Rust por capas + Tauri 2 + Svelte, y la web en Astro) está en [`docs/ARQUITECTURA.md`](docs/ARQUITECTURA.md). También hay una línea de comandos de desarrollo, `infernales-cli` (`cargo run -p launcher-cli`), que no viaja en el instalador.

## Estado del proyecto

**Versión 0.5, en desarrollo.** Es la primera versión pública (prerelease) y todavía sin firma de código. Lo que sigue: mods con Fabric y Modrinth, configuración recomendada para tu PC, inicio de sesión con Microsoft, firma del instalador, actualizaciones y Linux y macOS. El plan está en [`docs/PLANIFICACION.md`](docs/PLANIFICACION.md) y los cambios en [`CHANGELOG.md`](CHANGELOG.md).

Los fallos y las ideas van en los [issues](https://github.com/Froaky/infernales-launcher/issues). Una vulnerabilidad se reporta en privado: ver [`SECURITY.md`](SECURITY.md).

## Participar

Leé [`AGENTS.md`](AGENTS.md) (las reglas son obligatorias, también para herramientas de IA) y [`CONTRIBUTING.md`](CONTRIBUTING.md). El resto de la documentación está en [`docs/`](docs/): arquitectura, rendimiento, planificación y decisiones registradas.

## Licencia

[GPL-3.0-only](LICENSE).

## Aviso de marca

*Infernales is not an official Minecraft product; it is not approved by or associated with Mojang or Microsoft.*
Infernales no es un producto oficial de Minecraft: no está aprobado por Mojang ni por Microsoft, ni asociado a ellos. Minecraft es una marca de Mojang AB.
