# Registro de cambios

Todos los cambios importantes de Infernales se anotan acá.

El formato sigue [Keep a Changelog](https://keepachangelog.com/es-ES/1.1.0/) y el proyecto usa [Versionado Semántico](https://semver.org/lang/es/).

## [Sin publicar]

### Agregado

- Esqueleto del núcleo en Rust: crates `launcher-domain`, `launcher-app`, `launcher-infra` y `launcher-cli`.
- Herramientas que hacen cumplir las reglas del repositorio: `just`, `lefthook`, `cargo deny`, verificación de capas, de traducciones y de presupuestos de tamaño.
- Integración continua en GitHub Actions (Windows y Linux).
- Verificación que rechaza firmas de herramientas automáticas en commits y PR.
- Lectura del JSON de cada versión de Minecraft (formato viejo y moderno), evaluación de las reglas por sistema, arquitectura y opciones, y herencia de perfiles como los de Fabric. El JSON se verifica con el SHA-1 que publica Mojang.
- Comando `infernales-cli version <id>`: muestra la clase principal, la versión de Java, la cantidad de librerías para este sistema y el índice de recursos de una versión.

### Seguridad

- Las redirecciones HTTP se revisan en cada salto: solo se siguen hacia HTTPS y hacia un dominio de la lista cerrada, con un máximo de 5. Antes se seguían las redirecciones sin revisar el destino, así que un dominio permitido podía mandar al launcher a uno que no lo estaba.
