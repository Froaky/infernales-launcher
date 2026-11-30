## Qué cambia

<!-- Una o dos frases. Qué historia del plan o issue resuelve. -->

## Por qué

<!-- El problema o la necesidad, no la lista de archivos tocados. -->

## Cómo se probó

<!-- Pruebas nuevas, y qué se verificó a mano si hace falta. -->

## Capa o capas tocadas

- [ ] domain
- [ ] app
- [ ] infra
- [ ] cli / Tauri
- [ ] ui
- [ ] docs / otros

## Lista de "terminado"

- [ ] Cumple la regla de dependencia entre capas.
- [ ] Tiene pruebas y están en verde; `just check` pasa.
- [ ] La API pública y los módulos nuevos están documentados.
- [ ] Se actualizaron los documentos afectados y el `CHANGELOG.md`.
- [ ] No agrega dependencias ni dominios de red sin justificación (ver abajo).
- [ ] No supera ningún presupuesto de `docs/RENDIMIENTO.md`.
- [ ] Los textos nuevos de la interfaz están en los archivos de traducción.
- [ ] Es un cambio chico y de una sola idea.

## Si agrega una dependencia

<!-- Completar la lista de docs/RENDIMIENTO.md §7 y pegar el cambio de tamaño (cargo bloat antes y después). Borrar esta sección si no aplica. -->

## Capturas

<!-- Solo si cambia la interfaz. -->
