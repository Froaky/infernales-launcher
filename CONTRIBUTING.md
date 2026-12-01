# Cómo aplicar un buen cambio

Sirve igual para una persona que para una herramienta de IA. Antes de empezar, leé [`AGENTS.md`](AGENTS.md): sus reglas son obligatorias.

## El camino de un cambio, paso a paso

1. **Entendé el pedido.** Una historia del plan (`docs/PLANIFICACION.md`) o un issue. Si no está claro, preguntá antes de escribir código.
2. **Ubicá la capa.** Con [`docs/ARQUITECTURA.md`](docs/ARQUITECTURA.md), decidí dónde va cada pieza (reglas en `domain`, casos de uso en `app`, adaptadores en `infra`, etc.).
3. **Buscá si ya existe.** Mirá el código vecino. Reutilizá o generalizá antes de crear.
4. **Creá la rama:** `tipo/descripcion-corta`, por ejemplo `feat/instalar-fabric`.
5. **Escribí la prueba primero** para la lógica de `domain` y `app`. Verificá que falla por la razón correcta.
6. **Implementá lo mínimo** para que pase. Nada que no pida la historia.
7. **Refactorizá** con las pruebas en verde: nombres, funciones chicas, sin duplicación (a la tercera repetición).
8. **Documentá:** `///` en lo público, `README.md` si cambia una carpeta, `CHANGELOG.md` si el usuario lo nota, y los documentos que queden desactualizados.
9. **Corré `just check`.** Tiene que pasar entero. Si falla, se arregla; no se silencia.
10. **Commit convencional** y **PR chico** con la plantilla completa.

## Comandos del día a día

| Comando | Qué hace |
|---|---|
| `just dev` | Abre la app en modo desarrollo. |
| `just test` | Corre todas las pruebas. |
| `just check` | Formato, linter, pruebas (Rust y scripts), interfaz (`npm ci`, `svelte-check` y pruebas de `app/ui`), `cargo deny`, dependencias sin usar, verificación de capas y presupuestos de tamaño. **Es el criterio de "listo".** |
| `just fmt` | Formatea el código. |
| `just size` | Mide instalador, ejecutable e interfaz contra los presupuestos. |
| `just gen-types` | Regenera los tipos de TypeScript desde Rust. |

(Se crean en el hito H0.)

## Commits

Formato: `type(scope): description in English, imperative mood, no trailing period`.

| Tipo | Cuándo |
|---|---|
| `feat` | Una función nueva para el usuario |
| `fix` | Se corrige un error |
| `refactor` | Cambia la estructura sin cambiar el comportamiento |
| `perf` | Mejora peso, velocidad o consumo |
| `test` | Solo pruebas |
| `docs` | Solo documentación |
| `build` / `ci` / `chore` | Compilación, integración continua, tareas varias |

Ejemplos:

```
feat(mods): install required dependencies
fix(downloader): retry when the server drops the connection
perf(assets): skip files that already have a valid hash
refactor(launch): extract classpath building
```

Un cambio incompatible lleva `!` (`feat(api)!: ...`) y una explicación en el cuerpo. Los commits no llevan firmas ni marcas de herramientas: el hook `commit-msg` y el CI lo verifican con `scripts/check-commit-message.mjs` (`just check-commit-message <archivo>` para probarlo a mano).

## Pull requests

- **Una idea por PR** y chico (orientativo: menos de 400 líneas). Si crece, se divide.
- Completá la plantilla (`.github/PULL_REQUEST_TEMPLATE.md`): qué cambia, por qué, cómo se probó y la lista de "terminado".
- Si agregás una dependencia: completá la lista de `docs/RENDIMIENTO.md` §7 y adjuntá el cambio de tamaño.
- Si cambia la interfaz: adjuntá una captura.
- La revisión mira, en este orden: **correcto → seguro → liviano → simple → claro**.

## Cuando una regla choca con lo que necesitás

No la saltes. Abrí una **decisión registrada** (`docs/decisiones/0000-plantilla.md`), explicá el contexto, las alternativas y las consecuencias, y proponé el cambio. Si se acepta, se actualiza `AGENTS.md` en el mismo PR.

## Versiones y lanzamientos

- Versionado semántico (`MAJOR.MINOR.PATCH`).
- Las versiones se publican **solo desde GitHub Actions**, con SHA256, SBOM y firma (ver `docs/VERIFICAR-RELEASE.md`); cómo se corta una y qué le toca a una persona está en `docs/PUBLICAR-RELEASE.md`.
- El `CHANGELOG.md` sigue el formato *Keep a Changelog*.
