# 0015. Los mods se verifican con SHA-512 y tamaño; se suma `sha2` con las *features* justas

- **Estado:** Aceptada
- **Fecha:** 2026-12-01

## Contexto

Un mod es código de terceros que corre con los permisos del jugador. Modrinth publica para cada archivo un `sha1`, un `sha512` y el tamaño en bytes. SHA-1 no resiste colisiones; SHA-512 sí. Hasta ahora el descargador verificado solo sabía comparar SHA-1 (el único hash de Mojang), y el árbol de dependencias de `launcher-infra` tenía `sha1` y `md-5`, pero no un SHA-512.

## Decisión

- **Se verifica SHA-512 y tamaño.** `ExpectedHash` suma la variante `Sha512(Sha512Hex)`; el descargador (`HttpDownloader`) elige el algoritmo del hash esperado (`IncrementalDigest::matching`) y calcula el hash **mientras el cuerpo llega**, en el mismo recorrido de siempre. El SHA-1 de Modrinth no se usa para nada. Un archivo del que Modrinth no publica SHA-512 no se ofrece (el adaptador lo descarta antes de que llegue al dominio).
- **Se reutiliza el descargador verificado**, con su cancelación, su progreso, sus reintentos y su `.part` que se borra. No hay un segundo descargador para mods.
- **Se suma la dependencia `sha2` 0.10** (`default-features = false`) a `launcher-infra`, la única capa que calcula hashes. Es de la misma familia `digest 0.10` que `sha1` y `md-5`, y **ya estaba en el árbol**: `tauri-codegen` y `wry` la usan, así que no agrega ningún crate nuevo a `Cargo.lock`.

Lista de verificación de `docs/RENDIMIENTO.md` §7:

1. ¿Se resuelve con la biblioteca estándar? No: SHA-512 propio serían cientos de líneas de criptografía.
2. ¿Cuánto suma al ejecutable? **18,1 KiB** de `.text` según `cargo bloat --release -p infernales-app --crates`, como cota superior (el ejecutable entero creció 235 KiB, todo el núcleo de mods incluido, de 5.222 a 5.457 KiB contra el presupuesto de 6.144 KiB).
3. ¿Qué trae? `digest`, `block-buffer`, `crypto-common`, `generic-array`, `cfg-if`, `cpufeatures`: todos ya en el árbol por `sha1` y por Tauri (`cargo tree -p launcher-infra -e normal`).
4. ¿*Features* justas? Sin `std` ni `asm` ni `oid`: solo el código portable.
5. ¿Licencia? MIT o Apache-2.0: `cargo deny check` pasa.
6. ¿Mantenimiento y avisos? Es de RustCrypto; `cargo audit`/`cargo deny` sin avisos.
7. ¿Hay algo equivalente? No: `sha1` y `md-5` no calculan SHA-512.
8. ¿Más de ~100 KB? No: 18,1 KiB.

## Alternativas consideradas

| Alternativa | Por qué no |
|---|---|
| Verificar solo el SHA-1 que también publica Modrinth | Más débil, y es el hash que justamente se quiere dejar de usar para código de terceros. |
| Escribir un SHA-512 propio | Criptografía hecha a mano: más riesgo y más código que una dependencia que ya está en el árbol. |
| Otro descargador solo para mods | Duplica la verificación, la cancelación y los reintentos; AGENTS.md pide que toda descarga pase por `Downloader`. |
| `ring` o `openssl` | Más pesados y con C; `sha2` ya estaba compilado por Tauri. |

## Consecuencias

- **Buenas:** los mods se comprueban con un hash fuerte y con el tamaño; un servidor que mande bytes de más se corta en el acto; un archivo que no coincide nunca llega a la carpeta de mods.
- **Costos o riesgos:** lo que protege SHA-512 es que el archivo sea el que Modrinth declaró, no que Modrinth sea confiable (ver `SECURITY.md`). La reparación completa de la instalación (`Verification::Full`) no revisa mods: se comprueban al instalar.
- **Medición:** ver `docs/RENDIMIENTO.md` (medición después del núcleo de mods).
