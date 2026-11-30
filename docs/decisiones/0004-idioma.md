# 0004. Idioma del código y textos de la interfaz

- **Estado:** Aceptada
- **Fecha:** 2026-11-30

## Contexto

El proyecto nace en Salta y su público principal habla español, pero es código abierto: atrae colaboradores de todo el mundo, y la industria y las herramientas de IA trabajan mejor con el código y los comentarios en inglés.

## Decisión

**Todo lo que se programa va en inglés** y **todo lo que ve el usuario va en archivos de traducción.**

| Qué | Idioma |
|---|---|
| Identificadores (variables, funciones, tipos, archivos, carpetas) | Inglés |
| Comentarios, documentación del código (`///`, `//!`, TSDoc) y nombres de pruebas | Inglés |
| Mensajes de commit, títulos de PR y de issues | Inglés |
| Códigos de error y claves de traducción (`download.hash_mismatch`) | Inglés |
| **Textos de la interfaz y de la web** | **Archivos de traducción** (`es.json` y `en.json`); idioma por defecto según el sistema |
| Documentos de proyecto (`docs/`, `AGENTS.md`, planificación) | Español por ahora; se traducen al inglés antes de publicar el repositorio (hito H8) |

## Alternativas consideradas

| Alternativa | Por qué no |
|---|---|
| Código y comentarios en español | Mezcla con las palabras reservadas y las bibliotecas en inglés, y limita a los colaboradores. |
| Textos de la interfaz escritos en el código | Obliga a tocar el código para traducir y complica agregar idiomas. |

## Consecuencias

- **Buenas:** código estándar y legible para cualquiera; agregar un idioma es sumar un archivo, sin tocar la lógica.
- **Costos o riesgos:** hay que mantener `es.json` y `en.json` sincronizados; se verifica en CI que ambos tengan las mismas claves.
- **Qué hay que hacer:** crear la verificación de claves de traducción en el hito H0 y traducir los documentos de proyecto antes de publicar.
