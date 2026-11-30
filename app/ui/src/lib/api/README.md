# lib/api

**El único lugar** de la interfaz que llama a Tauri (`invoke`). Expone funciones tipadas y convierte los errores del núcleo en `ApiError` (`code` = clave de traducción).

- `generated/`: tipos creados desde Rust con `ts-rs`. No se editan a mano; se regeneran con `cargo test -p infernales-app`.

Qué NO es: no tiene estado ni reglas; eso va en los stores de cada feature.
