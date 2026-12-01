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

Los comandos del H5 (`update_instance_settings`, `rename_instance`, `duplicate_instance`, `open_instance_folder`, `repair_instance`, `get_settings`, `update_settings`) validan como el núcleo y con **los mismos códigos de error y parámetros** (`mock/mock-rules.ts`): nombre (vacío, largo, caracteres, reservado), memoria (`instance.invalid_memory` y `instance.memory_above_computer`; la simulación finge un equipo de 16 GB: recomendada 8 GB, tope 12 GB), argumentos de JVM (vacío, largo, control, `-Xmx`/`-Xms`, más de 32) y tamaño de ventana. Cambiar, renombrar y duplicar se rechazan con `operation.already_running` mientras la instancia instala, repara o juega. `mock-core.test.ts` lo comprueba.

Una instalación o un "jugar" con error a pedido fallan a mitad de la primera etapa. Solo se activa en desarrollo: `import.meta.env.DEV` es `false` en el *build* de producción y la simulación no entra al paquete.

Los comandos de mods (`search_mods`, `get_mod`, `get_mod_icon`, `list_recipes`, `plan_mod_*`, `install_mods`, `update_mods`, `list_instance_mods`, `remove_mods`) contestan lo mínimo (listas vacías y los errores `mods.*`): el simulador de las pantallas de mods agrega sus datos de ejemplo en `mock/mock-mods.ts`. `install_mods` y `update_mods` muestran las etapas de una instalación común.

Qué NO es: no tiene estado de pantalla ni reglas; eso va en los stores de cada feature.
