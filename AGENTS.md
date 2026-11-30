# Reglas del repositorio

Este archivo es **obligatorio** para cualquiera que cambie algo en Infernales: una persona, una IA o un script. Es la fuente de verdad. Si otro documento lo contradice, gana este.

> Si una regla estorba, no la saltes: proponé el cambio con una decisión registrada (ver `docs/decisiones/`).

## Antes de tocar nada

Leé, en este orden:

1. Este archivo.
2. [`docs/ARQUITECTURA.md`](docs/ARQUITECTURA.md): dónde va cada cosa.
3. [`docs/RENDIMIENTO.md`](docs/RENDIMIENTO.md): presupuestos de peso y recursos.
4. [`CONTRIBUTING.md`](CONTRIBUTING.md): cómo aplicar un cambio paso a paso.

## 1. Principios, en orden de prioridad

1. **Correcto**: hace lo que dice y falla de forma clara.
2. **Seguro**: respeta la lista de dominios, verifica hashes y no filtra datos (ver §10).
3. **Liviano**: poco peso en disco y poco uso de CPU, memoria y red (ver §7).
4. **Simple**: la solución más chica que resuelve el problema (KISS, YAGNI).
5. **Claro**: se entiende sin que nadie lo explique.

Cuando dos principios chocan, gana el de número menor.

## 2. Arquitectura limpia

**Regla de dependencia: el código solo depende hacia adentro.**

```
launcher-domain  ←  launcher-app  ←  launcher-infra  ←  launcher-cli / app (Tauri)
   (reglas)         (casos de uso      (adaptadores:       (raíces de composición:
                     y puertos)         red, disco, SO)     arman todo)
```

| Capa | Contiene | Prohibido |
|---|---|---|
| **domain** | Entidades, tipos de valor y reglas puras (versiones, instancias, perfil de PC, recomendaciones). | Entrada/salida, `async`, `tokio`, `reqwest`, `std::fs`, hora actual, cualquier crate de infraestructura. |
| **app** | Casos de uso y **puertos** (traits) que describen lo que necesitan del mundo. | Saber cómo se hace una descarga, un archivo o un proceso. |
| **infra** | **Adaptadores** que implementan los puertos: HTTP, sistema de archivos, Modrinth, Fabric, hardware, procesos, llavero. | Reglas de negocio. |
| **cli / Tauri** | Arman los adaptadores, los inyectan en los casos de uso y los exponen. Los comandos son **delgados**: convierten datos y llaman a un caso de uso. | Lógica de negocio. |
| **UI (Svelte)** | Pantallas, estado de la vista y llamadas tipadas a los comandos. | Reglas de negocio, rutas del disco, acceso directo a la red. |

Detalle y ejemplos en [`docs/ARQUITECTURA.md`](docs/ARQUITECTURA.md).

## 3. SOLID aplicado

| Principio | Cómo se cumple acá |
|---|---|
| **S**: una sola responsabilidad | `Downloader` solo descarga y verifica. `VersionResolver` solo resuelve versiones. `LaunchCommandBuilder` solo arma el comando. Si una descripción lleva una "y", se divide. |
| **O**: abierto a extender, cerrado a modificar | Agregar un cargador de mods o una fuente de mods es **implementar un trait** y registrarlo, sin editar el lanzamiento. |
| **L**: sustitución | Cualquier implementación de un puerto cumple su contrato. Cada puerto tiene una **batería de pruebas de contrato** que corre contra todas sus implementaciones, incluida la falsa. |
| **I**: interfaces chicas | Puertos con pocas operaciones (`HashVerifier`, `FileStore`, `Clock` por separado), no un `Storage` gigante. |
| **D**: depender de abstracciones | Los casos de uso reciben puertos, nunca tipos concretos. Los adaptadores se inyectan en la raíz de composición. |

## 4. Código limpio

**Nombres**
- Los nombres dicen **qué es** o **qué hace**: `resolve_java_runtime`, no `process_data`. Sin abreviaturas raras.
- Booleanos como pregunta: `is_cached`, `has_dependencies`. Funciones como verbo, tipos como sustantivo.
- Prohibidos `utils`, `helpers`, `common`, `misc`, `manager` como nombre de módulo: nombrá lo que contienen.

**Funciones y archivos**
- Una función hace **una cosa** y trabaja en **un solo nivel de abstracción**.
- Máximo orientativo: 30 líneas por función, 4 parámetros (si hay más, un struct), 300 líneas por archivo.
- Retorno temprano en vez de anidar `if`. Máximo 3 niveles de indentación.
- Sin parámetros booleanos que cambian el comportamiento: usá dos funciones o un `enum`.
- Sin números ni textos mágicos: constantes con nombre, en un solo lugar.
- Inmutable por defecto. `mut` solo cuando hace falta.

**Comentarios**
- El código explica el **qué**. Los comentarios explican el **por qué**: una restricción, un error de un servicio externo, una decisión.
- No se deja código comentado ni `TODO` sin un issue asociado (`TODO(#123)`).

**Errores**
- Errores **tipados** por capa (`thiserror`), nunca `String` ni `Box<dyn Error>` en la API pública.
- Prohibido `unwrap()`, `expect()`, `panic!`, `todo!`, `dbg!` fuera de pruebas (lo hace cumplir clippy).
- Los mensajes para el usuario son **claves de traducción**, no texto escrito en el código.

**Tipos**
- **Hacer imposibles los estados inválidos.** Un nombre de jugador válido es un tipo `PlayerName`, no un `String` que se valida en diez lugares ("parse, don't validate").
- Sin `unsafe`. Si hace falta, requiere una decisión registrada.

## 5. Otras prácticas obligatorias

- **DRY con criterio:** se abstrae a la **tercera** repetición, no antes. Una abstracción equivocada cuesta más que una duplicación.
- **YAGNI:** no se escribe código "por si acaso". Solo lo que pide una historia del plan.
- **Composición sobre herencia.** **Ley de Deméter:** hablá con tus vecinos, no con los vecinos de tus vecinos.
- **Separar órdenes de consultas (CQS):** una función o cambia estado o devuelve un dato, no ambas cosas.
- **Fallar rápido:** validar en el borde, y dentro del núcleo confiar en los tipos.
- **Operaciones idempotentes:** reintentar una descarga o una instalación no rompe nada.
- **Determinismo:** mismas entradas, mismas salidas. La hora, el azar y el sistema de archivos entran por puertos.
- **Mínimo privilegio:** permisos de Tauri y dominios de red limitados a lo estrictamente necesario.
- **Regla del boy scout:** dejá el archivo un poco mejor de como lo encontraste, sin mezclar refactor con funcionalidad en el mismo cambio.
- **Accesibilidad e i18n desde el día 1:** teclado, contraste y cero textos fijos en la interfaz.
- **Observabilidad:** registros con `tracing` y niveles claros. Nunca datos personales ni rutas completas del usuario en los registros.

## 6. Reutilización

Antes de escribir algo nuevo:

1. **Buscá** si ya existe (`grep` por nombre y por concepto) en `domain`, `app` y `infra`.
2. Si existe parecido, **extendelo o generalizalo**. No lo copies.
3. Un concepto vive **en un solo lugar**: toda descarga pasa por `Downloader`, toda ruta por `AppPaths`, toda hora por `Clock`.
4. Los tipos que cruzan Rust ↔ TypeScript se **generan** desde Rust (`ts-rs`). No se escriben dos veces a mano.
5. Las falsificaciones para pruebas viven en el módulo `testing` de `launcher-app` (solo se compila para pruebas o con la *feature* `testing`) y se reutilizan en todas las capas.

## 7. Livianidad (requisito, no deseo)

El detalle y los presupuestos están en [`docs/RENDIMIENTO.md`](docs/RENDIMIENTO.md). Lo esencial:

- **Cada dependencia necesita una justificación.** Si se puede hacer con la biblioteca estándar o con 30 líneas propias, no se agrega. Sin *features* por defecto: se activan solo las que se usan.
- **Nunca cargar en memoria un archivo completo** que se puede procesar en flujo. Descargar, calcular el hash y escribir a disco en un solo recorrido.
- **Nada en segundo plano que no sea necesario:** sin sondeos periódicos ni temporizadores con la ventana oculta. Consumo ocioso cercano a cero.
- **Todo lo costoso es perezoso y a pedido:** la lectura del hardware, la búsqueda de mods y la carga de cada pantalla ocurren cuando se necesitan.
- **La interfaz se compila a lo mínimo:** sin librerías de componentes ni de animación. CSS propio y variables de `tokens.css`.
- **Se mide.** Un cambio que supera un presupuesto no se acepta sin una decisión registrada.

## 8. Documentación

- **Toda API pública** lleva documentación de Rust (`///`), con un ejemplo cuando sea útil. Cada módulo abre con `//!` explicando su propósito. `#![deny(missing_docs)]` en `domain` y `app`.
- **Toda función exportada** del front lleva TSDoc.
- Cada crate y cada carpeta de `ui/src/features/*` tiene un `README.md` corto: qué es, qué NO es y cómo se usa.
- Una decisión importante se registra en `docs/decisiones/` (una página, formato fijo).
- Un cambio visible para el usuario agrega una línea al `CHANGELOG.md` (sección *Sin publicar*, formato *Keep a Changelog*, versiones *SemVer*).
- La documentación se actualiza **en el mismo cambio** que el código. Documentación desactualizada es un error.

**Idioma:** todo lo que se programa va en **inglés**: identificadores, comentarios, documentación del código (`///`, `//!`, TSDoc), nombres de pruebas, mensajes de commit y títulos de PR. Todo lo que ve el usuario va en **archivos de traducción** (`es.json` y `en.json`), nunca escrito en el código, y CI verifica que ambos tengan las mismas claves. Los documentos de proyecto (`docs/`) están en español por ahora. Ver `docs/decisiones/0004-idioma.md`.

## 9. Pruebas

- **Primero la prueba** para la lógica de `domain` y `app` (TDD recomendado).
- Pirámide: muchas pruebas unitarias rápidas, algunas de integración con servidores falsos, pocas de interfaz de punta a punta.
- Las pruebas unitarias **no tocan la red ni el disco real**: usan las falsificaciones de `launcher_app::testing`.
- Nombre que describe el comportamiento: `rejects_download_when_hash_does_not_match`.
- Deterministas: sin `sleep`, sin depender del orden, sin hora real.
- Cobertura mínima orientativa: `domain` 90 %, `app` 80 %, `infra` 60 %.
- Cada error corregido llega con una prueba que lo reproduce.

## 10. Seguridad

- Contactar **solo** los dominios de la lista cerrada (`AllowedHosts`). Se agrega un dominio solo con una decisión registrada y actualizando el README.
- **Todo archivo descargado se verifica por hash** antes de usarse.
- Rutas que vienen de datos remotos (zips, JSON) pasan por la función única de saneamiento. Prohibido el `..` y las rutas absolutas.
- Los procesos se lanzan con **argumentos en arreglo**, nunca armando un texto para una shell.
- **Sin telemetría. Sin secretos en el repositorio.** Los tokens van al llavero del sistema.
- La información del hardware **no sale de la PC**: el módulo no hace ninguna solicitud de red.

## 11. Git y cambios

- **Un cambio = una idea.** Cambios chicos (orientativo: menos de 400 líneas) y fáciles de revisar.
- Ramas: `tipo/descripcion-corta` (`feat/instalar-fabric`, `fix/hash-corrupto`).
- **Commits convencionales** (`feat`, `fix`, `refactor`, `perf`, `docs`, `test`, `build`, `ci`, `chore`), **en inglés**, en imperativo y sin punto final: `feat(mods): install required dependencies`.
- Los commits y los cambios **no llevan firmas ni marcas** de herramientas automáticas.
- No se mezcla refactor con funcionalidad en el mismo commit.
- La rama principal está protegida: no se sube directo, y la integración continua debe estar en verde.

## 12. Reglas para agentes de IA

Además de todo lo anterior:

1. **Leé antes de escribir:** los cuatro documentos de arriba y el código vecino al cambio.
2. **Planificá en voz alta:** decí qué vas a cambiar y en qué capa, antes de hacerlo.
3. **Cambio mínimo:** tocá solo lo necesario. No reformatees ni renombres archivos que no son parte del cambio.
4. **No inventes APIs.** Si no estás seguro de que una función, un crate o una opción existe, verificalo en el código o en la documentación del crate.
5. **No agregues dependencias** sin completar la lista de verificación de `docs/RENDIMIENTO.md`.
6. **No cambies una regla de este archivo** salvo que te lo pidan expresamente.
7. **Corré `just check` antes de dar algo por terminado** y reportá el resultado real, incluidas las fallas.
8. Si algo es ambiguo o choca con una regla, **preguntá** en vez de adivinar.

## 13. Definición de "terminado"

Un cambio está terminado cuando **todo** esto es cierto:

- [ ] Cumple la regla de dependencia entre capas.
- [ ] Tiene pruebas (la lógica nueva y el error corregido) y están en verde.
- [ ] `just check` pasa: formato, linter, pruebas, `cargo deny`, dependencias sin usar y presupuestos de tamaño.
- [ ] La API pública y los módulos nuevos están documentados.
- [ ] Se actualizaron los documentos afectados y el `CHANGELOG.md`.
- [ ] No agrega dependencias ni dominios sin justificación escrita.
- [ ] No supera ningún presupuesto de `docs/RENDIMIENTO.md`.
- [ ] Los textos nuevos de la interfaz están en los archivos de traducción.
- [ ] El commit sigue el formato convencional y el cambio es chico y de una sola idea.

## Herramientas que lo hacen cumplir

Se configuran en el hito H0 y se ejecutan con `just check` (y en la integración continua):

| Herramienta | Qué verifica |
|---|---|
| `rustfmt`, `clippy` (`pedantic` y las reglas de §4) | Formato y estilo. |
| `cargo deny`, `cargo audit` | Licencias, avisos de seguridad y duplicados. |
| `cargo machete` | Dependencias que no se usan. |
| `cargo bloat` y un script de presupuesto | Peso del binario y de cada dependencia. |
| `svelte-check`, ESLint, Prettier | Tipos y estilo del front. |
| `lefthook` | Ejecuta lo anterior antes de cada commit y de cada push. |
| Una verificación de capas en CI | Que `domain` y `app` no importen crates de infraestructura. |
