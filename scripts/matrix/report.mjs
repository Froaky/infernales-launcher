// Turns the results of a run into numbers a person reads.

/** "1,23 GB", "845 MB". Binary units, labelled the way the app labels them. */
export function formatBytes(bytes) {
  if (bytes === null || bytes === undefined) return '-';
  const megabytes = bytes / 1024 ** 2;
  if (megabytes < 1000) return `${Math.round(megabytes)} MB`;
  return `${(megabytes / 1024).toFixed(2).replace('.', ',')} GB`;
}

/** "45 s", "2 min 05 s". */
export function formatSeconds(seconds) {
  if (seconds === null || seconds === undefined) return '-';
  const whole = Math.round(seconds);
  if (whole < 60) return `${whole} s`;
  return `${Math.floor(whole / 60)} min ${String(whole % 60).padStart(2, '0')} s`;
}

const COLUMNS = [
  ['Versión', (r) => r.version],
  ['Java', (r) => r.java ?? '-'],
  ['Instalación', (r) => formatSeconds(r.installSeconds)],
  ['Hasta la ventana', (r) => formatSeconds(r.windowSeconds)],
  ['Descargado', (r) => formatBytes(r.downloadedBytes)],
  ['En disco (nuevo)', (r) => formatBytes(r.addedBytes)],
  ['Salida', (r) => (r.exitCode === null || r.exitCode === undefined ? '-' : String(r.exitCode))],
  ['Resultado', (r) => (r.problems.length === 0 ? 'OK' : `FALLA: ${r.problems.join('; ')}`)],
];

/** The results as a Markdown table, one row per version. */
export function toMarkdownTable(results) {
  const header = `| ${COLUMNS.map(([title]) => title).join(' | ')} |`;
  const divider = `| ${COLUMNS.map(() => '---').join(' | ')} |`;
  const rows = results.map((result) => `| ${COLUMNS.map(([, cell]) => cell(result)).join(' | ')} |`);
  return [header, divider, ...rows].join('\n');
}

const BUTTON = { true: 'habilitado', false: 'EN GRIS', null: '-' };
const CONNECTION = { refused: 'intentó y fue rechazada', 'no-attempt': 'NO lo intentó', 'not-tried': '-' };

/** The multiplayer part as a Markdown table: the button of the title screen and joining localhost. */
export function toMultiplayerTable(results) {
  const header = '| Versión | Botón «Multiplayer» | Unirse a localhost | Resultado |';
  const rows = results.map((result) => {
    const multiplayer = result.multiplayer;
    const button = BUTTON[String(multiplayer?.enabled ?? null)];
    const connection = CONNECTION[multiplayer?.connection ?? 'not-tried'];
    const outcome = multiplayer && multiplayer.problems.length === 0 ? 'OK' : `FALLA: ${(multiplayer?.problems ?? result.problems).join('; ') || 'sin datos'}`;
    return `| ${result.version} | ${button} | ${connection} | ${outcome} |`;
  });
  return [header, '| --- | --- | --- | --- |', ...rows].join('\n');
}
