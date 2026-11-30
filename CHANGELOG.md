# Registro de cambios

Todos los cambios importantes de Infernales se anotan acá.

El formato sigue [Keep a Changelog](https://keepachangelog.com/es-ES/1.1.0/) y el proyecto usa [Versionado Semántico](https://semver.org/lang/es/).

## [Sin publicar]

### Agregado

- Esqueleto del núcleo en Rust: crates `launcher-domain`, `launcher-app`, `launcher-infra` y `launcher-cli`.
- Herramientas que hacen cumplir las reglas del repositorio: `just`, `lefthook`, `cargo deny`, verificación de capas, de traducciones y de presupuestos de tamaño.
- Integración continua en GitHub Actions (Windows y Linux).
- Verificación que rechaza firmas de herramientas automáticas en commits y PR.
