# Fixtures de versiones

Metadatos JSON de versiones de Minecraft y de un perfil de Fabric, usados por las pruebas de
`launcher-infra` (`tests/version_fixtures.rs`). **Son metadatos públicos que describen qué
archivos necesita cada versión. No incluyen archivos del juego** (ni el jar del cliente, ni
librerías, ni recursos), y las pruebas no los descargan.

Se capturaron una sola vez, el 2026-11-30 (`1.8.9`, `1.19.4`, `1.20.6` y `1.21.1`, el 2026-12-01), desde los servidores oficiales, sin modificarlos ni
reformatearlos. El SHA-1 de cada archivo de Mojang se verificó contra el que publica
`https://piston-meta.mojang.com/mc/game/version_manifest_v2.json`, y la prueba
`every_fixture_matches_its_recorded_sha1` vuelve a comprobarlo en cada corrida. Fabric no publica
un hash del perfil: el SHA-1 que figura es el del archivo tal como se descargó.

| Archivo | Por qué está | Tamaño (bytes) | SHA-1 |
|---|---|---:|---|
| `1.7.10.json` | Formato viejo: `minecraftArguments`, natives con `classifiers`, `${arch}` | 14 777 | `ed5d8789ed29872ea2ef1c348302b0c55e3f3468` |
| `1.8.9.json` | Formato viejo con `authlib` 1.5.21 (la matriz de pruebas manuales) | 18 244 | `d546f1707a3f2b7d034eece5ea2e311eda875787` |
| `1.12.2.json` | Último con `minecraftArguments` | 18 416 | `832d95b9f40699d4961394dcf6cf549e65f15dc5` |
| `1.16.5.json` | `arguments` modernos con natives viejos; regla `os.version` y `os.arch` | 29 287 | `fba9f7833e858a1257d810d21a3a9e3c967f9077` |
| `1.18.2.json` | Java 17 (`java-runtime-beta`) | 30 533 | `1a561f13f2d007d968f01636e726bbb5aabbf01f` |
| `1.19.4.json` | `authlib` 3.18.38 (la matriz de pruebas manuales) | 34 471 | `20796a3daaa39e91efa5227d8692dd711e2a5167` |
| `1.20.1.json` | Natives como librerías con clasificador (`g:a:v:natives-…`) y *quick play* | 35 038 | `b5489b3b37d583dd6d6e6c4b8db4e02784b01efb` |
| `1.20.6.json` | `authlib` 6.0.54 y Java 21 (la matriz de pruebas manuales) | 38 467 | `dddcdc4566ff5a4d004f7face9cfdde41e5d26fa` |
| `1.21.1.json` | `authlib` 6.0.54 (la matriz de pruebas manuales) | 38 472 | `ff28881989ffb510d0a02b605b0aeff6aebc314b` |
| `26.3.json` | Última versión estable al capturar (Java 25) | 45 476 | `daeed026145a189ff7234dcd8ed5b916dc18fa9b` |
| `26.4-pre-2.json` | Último *snapshot* al capturar | 45 847 | `c065b489e743461297dacc2c323dad80036a9d69` |
| `fabric-loader-0.20.1-1.20.1.json` | Perfil de Fabric (loader estable 0.20.1) que hereda de 1.20.1 | 2 922 | `192c8d1506306cdb1de89095c29dfd13df8bb668` |

**Total: 351 950 bytes (unos 344 KiB).**

## Origen

- Mojang: `https://piston-meta.mojang.com/v1/packages/<sha1>/<id>.json`, con el `<sha1>` de la
  tabla (es la URL que da el manifiesto para cada versión).
- Fabric: `https://meta.fabricmc.net/v2/versions/loader/1.20.1/0.20.1/profile/json`.

## Cómo actualizar

1. Descargá el archivo nuevo desde la URL de origen y verificá su SHA-1 contra el manifiesto.
2. Copialo sin cambios (los `.json` de esta carpeta no se convierten a otro fin de línea; ver
   `.gitattributes`).
3. Actualizá la tabla y las expectativas de `tests/version_fixtures.rs`.
