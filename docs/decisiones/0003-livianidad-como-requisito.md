# 0003. La livianidad es un requisito medido

- **Estado:** Aceptada
- **Fecha:** 2026-11-30

## Contexto

Un launcher no debería competir con el juego por memoria ni por procesador, y el peso del instalador influye en la confianza de quien lo descarga.

## Decisión

El peso y el consumo de recursos tienen **presupuestos numéricos** (`docs/RENDIMIENTO.md`) que se miden en CI. Toda dependencia nueva pasa por una lista de verificación, y una regresión de más del 5 % requiere una decisión registrada.

## Alternativas consideradas

| Alternativa | Por qué no |
|---|---|
| Optimizar "cuando haga falta" | Las dependencias y los hábitos pesados se acumulan y después son caros de sacar. |

## Consecuencias

- **Buenas:** el peso se mantiene bajo desde el principio y queda registrado.
- **Costos o riesgos:** los números iniciales son estimaciones; hay que medirlos en H0 y H4 y ajustarlos.
- **Qué hay que hacer:** crear `just size` y los scripts de medición en H0.
