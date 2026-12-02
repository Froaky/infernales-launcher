import type { ReasonDto, RecommendationDto, SettingDto, SettingValueDto, TuningReportDto } from '../../lib/api';
import { formatMemory } from '../../lib/format/format';
import { t } from '../../lib/i18n';

/** The frames-per-second value the core uses for "no limit". */
export const UNLIMITED_FPS = 260;

/** The row that installs mods: it never starts ticked, because installing needs its own confirmation. */
const MODS_SETTING: SettingDto = 'performance_mods';

/** Whether the player can tick a row: only a row that would change something. */
export function isTickable(row: RecommendationDto): boolean {
  return row.is_change;
}

/** The rows that start ticked: every one that changes something, except the mods. */
export function initialTicks(rows: readonly RecommendationDto[]): ReadonlySet<SettingDto> {
  return new Set(rows.filter((row) => isTickable(row) && row.setting !== MODS_SETTING).map((row) => row.setting));
}

/** `ticks` with `setting` ticked or unticked; a row that cannot change is left as it was. */
export function toggled(ticks: ReadonlySet<SettingDto>, rows: readonly RecommendationDto[], setting: SettingDto): ReadonlySet<SettingDto> {
  const row = rows.find((candidate) => candidate.setting === setting);
  if (row === undefined || !isTickable(row)) return ticks;
  const next = new Set(ticks);
  if (!next.delete(setting)) next.add(setting);
  return next;
}

/** The names of the ticked rows, in the order of the report: the only thing `apply_tuning` receives. */
export function settingsToApply(report: TuningReportDto, ticks: ReadonlySet<SettingDto>): SettingDto[] {
  return report.recommendations.filter((row) => isTickable(row) && ticks.has(row.setting)).map((row) => row.setting);
}

/** Whether at least one row would change something. */
export function hasChanges(report: TuningReportDto): boolean {
  return report.recommendations.some(isTickable);
}

/** Whether the mods row cannot be applied because the instance has no mod loader. */
export function needsLoader(report: TuningReportDto): boolean {
  return report.recommendations.some((row) => row.setting === MODS_SETTING && !row.is_applicable);
}

/** A value as the player reads it: `4 GB`, `12 chunks`, `Sin límite`. `null` has no value yet. */
export function valueText(value: SettingValueDto | null, locale: string): string {
  if (value === null) return t('my_pc.value.none');
  switch (value.kind) {
    case 'megabytes': return formatMemory(value.value, locale);
    case 'chunks': return t('my_pc.value.chunks', { count: value.value });
    case 'frames_per_second': return value.value >= UNLIMITED_FPS ? t('tuning.value.unlimited') : t('my_pc.value.fps', { count: value.value });
    case 'particles': return t(`tuning.value.particles.${value.value}`);
    case 'graphics': return t(`tuning.value.graphics.${value.value}`);
    case 'jvm_arguments': return value.value.length === 0 ? t('my_pc.value.no_arguments') : value.value.join(' ');
    case 'mod_recipe': return t('my_pc.value.mod_recipe');
  }
}

/** The explanation of a row or of a part of the computer, in the language of the interface. */
export function reasonText(reason: ReasonDto): string {
  return t(reason.key, reason.params);
}

/** The moment of a copy (seconds since the Unix epoch) as a short date and time in the player's language. */
export function backupTime(takenAtSeconds: number, locale: string): string {
  return new Intl.DateTimeFormat(locale, { dateStyle: 'medium', timeStyle: 'short' }).format(new Date(takenAtSeconds * 1000));
}
