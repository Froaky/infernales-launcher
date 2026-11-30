# Infernales

Launcher de Minecraft Java de código abierto (GPL-3.0): liviano, auditable, con modo sin cuenta premium y login de Microsoft opcional.

> **Estado:** en desarrollo temprano. Todavía no hay versiones publicadas. El núcleo en Rust (dominio, casos de uso, adaptadores y una CLI) compila y tiene pruebas; la aplicación de escritorio y el sitio web están en construcción.

## Stack

Tauri 2 + Rust (workspace por capas) + Svelte/TypeScript para la interfaz; la web va en Astro. Las capas son `launcher-domain`, `launcher-app`, `launcher-infra` y `launcher-cli`; ver [`docs/ARQUITECTURA.md`](docs/ARQUITECTURA.md).

## Compilar y probar

Necesitás [Rust](https://rustup.rs/) (con `rustfmt` y `clippy`) y Node 24.

```powershell
cargo build --workspace
cargo test --workspace
node --test "scripts/**/*.test.mjs"
```

Con [`just`](https://just.systems/) instalado (`just setup` explica qué herramientas hacen falta):

| Comando | Qué hace |
|---|---|
| `just test` | Todas las pruebas. |
| `just check` | Formato, clippy, pruebas, capas, traducciones, `cargo deny`, dependencias sin usar y tamaños. Es el criterio de "listo". |
| `just fmt` | Formatea. |
| `just size` | Mide contra los presupuestos de tamaño. |

## Dominios con los que habla

Lista cerrada (`AllowedHosts`); cualquier otro host se rechaza. Agregar uno requiere una decisión registrada y actualizar esta lista.

| Dominio | Para qué |
|---|---|
| `piston-meta.mojang.com` | Manifiestos de versiones de Minecraft |
| `piston-data.mojang.com` | Archivos del juego (cliente, assets) |
| `launchermeta.mojang.com` | Metadatos de versiones |
| `launcher.mojang.com` | Cliente y configuración de logging de versiones viejas (por ejemplo 1.7.10) |
| `libraries.minecraft.net` | Bibliotecas del juego |
| `resources.download.minecraft.net` | Recursos (sonidos, idiomas) |
| `meta.fabricmc.net` | Metadatos del cargador Fabric |
| `maven.fabricmc.net` | Bibliotecas de Fabric |
| `api.modrinth.com` | Búsqueda de mods |
| `cdn.modrinth.com` | Descarga de mods e imágenes |

Sin telemetría. Más detalles en [`SECURITY.md`](SECURITY.md).

## Documentación

- [`AGENTS.md`](AGENTS.md): reglas obligatorias del repositorio (también para IAs).
- [`CONTRIBUTING.md`](CONTRIBUTING.md): cómo aplicar un cambio.
- [`docs/`](docs/): arquitectura, rendimiento, planificación y decisiones registradas.
- [`CHANGELOG.md`](CHANGELOG.md): registro de cambios.

## Licencia

GPL-3.0-only.
