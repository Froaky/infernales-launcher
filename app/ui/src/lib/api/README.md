# lib/api

**El único lugar** de la interfaz que habla con el núcleo de Rust. Expone funciones tipadas (`index.ts`) y convierte los errores del núcleo en `ApiError` (`code` = clave de traducción).

- `index.ts`: lo único que importa el resto de la interfaz (funciones `listInstances`, `playInstance`, `onOperationProgress`…).
- `contract.ts`: cada comando con sus argumentos y su resultado, y cada evento con su carga. Debe coincidir con `app/src-tauri` (ver su `README.md`, sección "Contrato").
- `tauri-backend.ts`: el único archivo que importa `@tauri-apps/api`.
- `generated/`: tipos creados desde Rust con `ts-rs`. No se editan a mano; se regeneran con `cargo test -p infernales-app`.
- `mock/`: simulación en memoria del núcleo, para armar pantallas en un navegador común.

## Backend simulado

```sh
# en app/ui
VITE_MOCK_API=1 npm run dev        # PowerShell: $env:VITE_MOCK_API='1'; npm run dev
```

Responde todos los comandos con datos en memoria: dos instancias, una dañada, ninguna cuenta elegida, progreso por etapas (unos 2 s por etapa), juego con líneas de log cada 250 ms. Errores a pedido:

- desde la consola del navegador: `infernalesMock.failNext('play_instance', 'download.interrupted', { file: 'x.jar' })`;
- desde la dirección: `?mockFail=install_instance:download.hash_mismatch,set_account:storage.failed`.

Los comandos del H5 (`update_instance_settings`, `rename_instance`, `duplicate_instance`, `open_instance_folder`, `repair_instance`, `get_settings`, `update_settings`) existen en la simulación solo para que los tipos compilen: aplican el cambio en memoria sin validar nada. Las reglas reales (límites de memoria y de argumentos, nombres, ocupado) están en el núcleo y en `app/src-tauri/README.md`.

Una instalación o un "jugar" con error a pedido fallan a mitad de la primera etapa. Solo se activa en desarrollo: `import.meta.env.DEV` es `false` en el *build* de producción y la simulación no entra al paquete.

Qué NO es: no tiene estado de pantalla ni reglas; eso va en los stores de cada feature.
