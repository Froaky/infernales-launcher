# 0002. Arquitectura limpia en crates por capas

- **Estado:** Aceptada
- **Fecha:** 2026-11-30

## Contexto

El proyecto va a crecer (mods, cargadores, Mi PC, más plataformas) y lo van a tocar personas y herramientas de IA. Necesitamos que cada cambio tenga un lugar obvio y que la lógica se pueda probar sin red ni disco.

## Decisión

Un *workspace* de Rust con una capa por crate (`domain`, `app`, `infra`, `cli`) más la app de Tauri como raíz de composición. La regla de dependencia apunta hacia adentro y se hace cumplir en CI. Las falsificaciones de los puertos viven en `launcher-app` bajo la *feature* `testing`: un crate `testkit` aparte generaría una dependencia circular con las pruebas de `app`. Detalle en `docs/ARQUITECTURA.md`.

## Alternativas consideradas

| Alternativa | Por qué no |
|---|---|
| Un solo crate con módulos | Nada impide que una capa importe a otra; la regla dependería solo de la disciplina. |
| Lógica en los comandos de Tauri | Ata el negocio a la interfaz y impide la CLI y las pruebas rápidas. |

## Consecuencias

- **Buenas:** pruebas rápidas sin entorno real, reutilización entre CLI y app, extensión por traits sin tocar el lanzamiento.
- **Costos o riesgos:** más archivos y algo de código de conexión al empezar.
- **Qué hay que hacer:** crear la verificación `scripts/check-layers` en el hito H0.
