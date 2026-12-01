# launcher-cli

La línea de comandos de Infernales (`infernales-cli`): una raíz de composición, como la app de escritorio. Arma los adaptadores reales, los inyecta en los casos de uso y muestra el resultado. No va en el instalador.

- `version <id>`, `install <id>` (`--dry-run`, `--repair`), `play --user <nombre> --version <id>` (`--memory`, `--print-command`, `--dry-run`). `play` juega la instancia que se llama como la versión y escribe el log de la partida como la app.

Qué NO es: no tiene lógica de negocio. Tampoco aplica `on_game_start`: no tiene ventana.
