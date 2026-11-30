# 0001. Stack tecnológico

- **Estado:** Aceptada (Svelte y "Windows primero" confirmados el 2026-11-30)
- **Fecha:** 2026-11-30

## Contexto

Hace falta un launcher de escritorio **muy liviano**, auditable y con pocas dependencias, que no requiera servidores propios.

## Decisión

| Parte | Elección |
|---|---|
| App de escritorio | Tauri 2 |
| Núcleo | Rust, en crates separados por capas |
| Interfaz | Svelte + TypeScript, CSS propio |
| Página web | Astro (estática) en Cloudflare Pages o GitHub Pages |
| Integración continua y lanzamientos | GitHub Actions |
| Tareas locales | `just` |
| Licencia | GPL-3.0 |

## Alternativas consideradas

| Alternativa | Por qué no |
|---|---|
| Electron | Empaqueta un navegador: instalador y memoria mucho más grandes. |
| Python con Qt | Más rápido de empezar, pero el empaquetado grande y los falsos positivos de antivirus contradicen el objetivo de confianza. |
| React en lugar de Svelte | Más ecosistema, pero más pesado y menos parecido a las maquetas. Sigue siendo una opción si se prioriza sumar colaboradores. |

## Consecuencias

- **Buenas:** instalador de pocos MB, ejecutable nativo, sin servidor que mantener.
- **Costos o riesgos:** hay que instalar Rust y las herramientas de compilación de Windows; menos gente conoce Svelte que React.
- **Qué hay que hacer:** confirmar Svelte y Windows primero antes del hito H0.
