# 0005. Cuándo un archivo ya instalado no se vuelve a bajar

- **Estado:** Aceptada
- **Fecha:** 2026-11-30

## Contexto

Instalar una versión dos veces no tiene que volver a bajar lo que ya está bien (`AGENTS.md` §5, idempotencia). Una versión moderna son unos 5.000 archivos (la 26.3: 5.226, unos 618 MB), casi todos objetos de assets. Verificar el SHA-1 de cada uno en cada instalación obliga a leer cientos de MB del disco solo para confirmar que nada cambió.

## Decisión

- **Verificación rápida (por defecto):** un archivo está bien si existe y tiene el tamaño publicado. Si no se publica tamaño (librerías de Fabric), alcanza con que exista.
- **Reparación (`--repair`):** se calcula el SHA-1 de cada archivo y se vuelve a bajar todo lo que no coincide. Las librerías cuyo hash solo viene del `.sha1` de Maven se vuelven a bajar siempre, porque ese hash no queda guardado en el disco.

La rápida es suficiente porque **ningún archivo llega a su destino sin que su tamaño y su hash se hayan verificado**: el descargador escribe en `<destino>.part` y solo renombra si todo coincide. Lo que la rápida no detecta es un archivo dañado **después** de instalado y con el mismo tamaño; para eso está la reparación.

## Alternativas consideradas

| Alternativa | Por qué no |
|---|---|
| Hashear todo en cada instalación | Lee cientos de MB por instalación para un caso raro (daño posterior). |
| Guardar un registro de lo instalado (hash, fecha) | Un archivo más que puede desincronizarse con el disco; no agrega seguridad frente a la rápida. |
| Guardar el `.sha1` de Maven junto a cada librería | Permitiría reparar sin red, pero suma archivos por unas pocas librerías chicas. Se puede agregar si hace falta. |

## Consecuencias

- **Buenas:** instalar de nuevo una versión completa solo consulta metadatos del disco (milisegundos) y no baja nada.
- **Costos o riesgos:** un archivo modificado a mano con el mismo tamaño pasa la verificación rápida hasta que se repara.
- **Qué hay que hacer a partir de ahora:** la interfaz (H4/H5) ofrece "Reparar" usando la verificación completa.
