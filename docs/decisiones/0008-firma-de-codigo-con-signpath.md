# 0008. Firma de código con SignPath Foundation

- **Estado:** Aceptada
- **Fecha:** 2026-12-01

## Contexto

Windows muestra "editor desconocido" y los antivirus desconfían de los ejecutables sin firmar, y Infernales vive de la confianza del público. Hacen falta firmas válidas sin pagar un certificado a nombre de una persona ni guardar una llave privada fuera de la CI. Azure Trusted Signing no está disponible para Argentina.

## Decisión

Se firma con **SignPath Foundation**, el programa gratuito para código abierto: el certificado es de la fundación, la firma se pide desde GitHub Actions y cada release necesita aprobación manual. Detalle, condiciones y pasos en [`docs/FIRMA-DE-CODIGO.md`](../FIRMA-DE-CODIGO.md).

## Alternativas consideradas

| Alternativa | Por qué no |
|---|---|
| Azure Trusted Signing | No está disponible para organizaciones o personas de Argentina. |
| Certum Open Source (≈ €69 al año) | Sirve de plan B: el certificado va a nombre de la persona y la llave está en un dispositivo, así que no firma desde la CI. |
| Certificado comercial (OV/EV) | Costo alto y la llave privada tendría que vivir en algún lado. |
| No firmar | Cada instalación empieza con una advertencia y más falsos positivos de antivirus. |

## Consecuencias

- **Buenas:** sin costo, firma desde CI sin llave propia, y la aprobación manual por release deja una barrera contra una release comprometida.
- **Costos o riesgos:** el editor mostrado es "SignPath Foundation". La aceptación es discrecional y exige un proyecto ya publicado, MFA y los textos públicos; puede demorar o ser rechazada.
- **Qué hay que hacer a partir de ahora:** publicar el 0.1 sin firmar, mantener iguales el nombre y la versión del producto en toda compilación, mantener la política de privacidad igual a la lista de dominios y, al ser aprobados, agregar el trabajo de firma al flujo de release.
