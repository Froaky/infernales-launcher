# 0012. Ajustes del launcher: `settings.json`, idioma y qué hace la ventana al abrir el juego

- **Estado:** Aceptada
- **Fecha:** 2026-12-01

## Contexto

La historia E4-05 pide que el launcher se minimice o se cierre al abrir el juego, a elección y de forma persistente. El plan también pide un selector de idioma. Hacen falta ajustes propios del launcher, distintos de los de cada instancia.

## Decisión

- **`settings.json`** en la carpeta de datos, con `schema_version` (1), escritura atómica y dos claves: `language` (`es` o `en`) y `on_game_start` (`keep_open`, `minimize` o `close`). Un valor desconocido hace el archivo dañado; uno de un launcher más nuevo no se lee ni se pisa. Puerto `SettingsStore` con batería de contrato.
- **Lectura que no falla:** `get_settings` devuelve los ajustes guardados o, si no hay archivo o no se puede usar (dañado, de un launcher más nuevo, ilegible), los valores por defecto. La interfaz tiene que poder arrancar siempre. Guardar sí informa por qué un archivo no se puede reemplazar (`settings.unsupported_schema`, `storage.failed`). Un archivo dañado se reemplaza al guardar.
- **Idioma por defecto:** el del sistema si es español o inglés, y español en cualquier otro caso (regla pura `Language::from_system_locale`, primer subcódigo sin distinguir mayúsculas). Se lee **una sola vez** y solo mientras no haya ajustes guardados: Linux, de `LC_ALL`/`LC_MESSAGES`/`LANG`; macOS, de `defaults read -g AppleLocale`; Windows, de `reg query` (primero `PreferredUILanguages`, el idioma de la interfaz de Windows, y si no está, `LocaleName`, el formato regional). Son programas con los argumentos en arreglo y sin ventana de consola; la alternativa sin programas externos exige llamar a la API del sistema, es decir `unsafe`, o sumar una dependencia para una sola lectura.
- **`on_game_start`, por defecto `keep_open`:**
  - `keep_open`: la ventana no se toca.
  - `minimize`: se minimiza al abrir el juego y vuelve (restaurada y con foco) cuando se cierra el último juego, solo si sigue minimizada.
  - `close`: se cierra la ventana al abrir el juego, lo que libera el WebView2 (la parte del launcher que más memoria usa); el juego sigue y el launcher sale cuando termina el último. Es el comportamiento que ya existía al cerrar la ventana a mano, ahora automático. Si otra instancia sigue instalando o reparando, la ventana **no** se cierra, porque cerrarla cancelaría ese trabajo.
- La decisión de qué hacer con la ventana es una función pura probada; solo dos funciones finas tocan las ventanas de Tauri.

## Alternativas consideradas

| Alternativa | Por qué no |
|---|---|
| Que la interfaz mande `navigator.language` y el núcleo no lea el sistema | El núcleo no podría decir cuál es el idioma por defecto sin la interfaz, y la CLI y las pruebas quedarían sin regla. |
| Dependencia `sys-locale` | Una dependencia más (con `unsafe` adentro) para una lectura que se hace una vez; `reg`/`defaults` alcanzan. |
| `close` como valor por defecto | Sorprende: la ventana desaparece sin que el jugador lo haya pedido. |
| `close` que siempre cierra | Cancelaría una instalación en curso de otra instancia. |

## Consecuencias

- **Buenas:** una opción persistente y probada, sin sondeos ni temporizadores, y el consumo en modo juego puede bajar al mínimo con `close`.
- **Costos o riesgos:** el formato regional de Windows no siempre coincide con el idioma de su interfaz (solo cuenta cuando `PreferredUILanguages` no está). En `close` no hay forma de volver a la ventana hasta que el juego termine (no hay ícono de bandeja; sigue pendiente, ver `docs/ARQUITECTURA.md` sección 14).
- **Qué hay que hacer a partir de ahora:** la pantalla de ajustes llama a `get_settings`/`update_settings` y aplica el idioma en la interfaz; el núcleo no traduce nada.
