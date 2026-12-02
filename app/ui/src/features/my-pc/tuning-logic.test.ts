import { describe, expect, it } from 'vitest';

import type { RecommendationDto, SettingDto, SettingValueDto, TuningReportDto } from '../../lib/api';
import { setLocale } from '../../lib/i18n';
import { hasChanges, initialTicks, isTickable, needsLoader, reasonText, settingsToApply, toggled, valueText } from './tuning-logic';

function row(setting: SettingDto, overrides: Partial<RecommendationDto> = {}): RecommendationDto {
  return {
    setting,
    current: null,
    recommended: { kind: 'chunks', value: 12 },
    reason: { key: 'tuning.reason.render_distance.medium', params: {} },
    is_applicable: true,
    is_change: true,
    ...overrides,
  };
}

const ROWS: RecommendationDto[] = [
  row('memory'),
  row('render_distance'),
  row('max_fps', { is_change: false }),
  row('performance_mods', { recommended: { kind: 'mod_recipe', value: 'smooth-performance' } }),
];

function report(rows: RecommendationDto[]): TuningReportDto {
  return { hardware: { cpu_name: null, cpu_threads: null, memory_mb: null, gpu_names: [], disk: null, screen: null }, tier: 'medium', factors: [], recommendations: rows, last_backup: null };
}

describe('which rows start ticked', () => {
  it('ticks the rows that change something, but never the mods', () => {
    expect([...initialTicks(ROWS)]).toEqual(['memory', 'render_distance']);
  });

  it('does not tick a row that cannot be applied', () => {
    expect([...initialTicks([row('memory', { is_applicable: false, is_change: false })])]).toEqual([]);
  });
});

describe('ticking rows', () => {
  it('toggles a row that changes something', () => {
    const ticks = initialTicks(ROWS);
    const withMods = toggled(ticks, ROWS, 'performance_mods');
    expect(withMods.has('performance_mods')).toBe(true);
    expect(toggled(withMods, ROWS, 'performance_mods').has('performance_mods')).toBe(false);
  });

  it('ignores a row that is already as recommended or is not in the table', () => {
    const ticks = initialTicks(ROWS);
    expect(toggled(ticks, ROWS, 'max_fps')).toBe(ticks);
    expect(toggled(ticks, ROWS, 'particles')).toBe(ticks);
    expect(isTickable(ROWS[2]!)).toBe(false);
  });

  it('does not change the set it was given', () => {
    const ticks = initialTicks(ROWS);
    toggled(ticks, ROWS, 'memory');
    expect(ticks.has('memory')).toBe(true);
  });
});

describe('what is sent to apply', () => {
  it('names only the ticked rows, in the order of the report', () => {
    const ticks = new Set<SettingDto>(['render_distance', 'memory', 'max_fps']);
    expect(settingsToApply(report(ROWS), ticks)).toEqual(['memory', 'render_distance']);
  });

  it('sends nothing when nothing is ticked', () => {
    expect(settingsToApply(report(ROWS), new Set())).toEqual([]);
  });
});

describe('what the table says about the instance', () => {
  it('knows when nothing would change', () => {
    expect(hasChanges(report(ROWS))).toBe(true);
    expect(hasChanges(report([row('memory', { is_change: false })]))).toBe(false);
  });

  it('knows when the instance has no loader for the mods row', () => {
    expect(needsLoader(report([row('performance_mods', { is_applicable: false, is_change: false })]))).toBe(true);
    expect(needsLoader(report(ROWS))).toBe(false);
  });
});

describe('how values read', () => {
  it('writes every kind of value for the player', () => {
    setLocale('es');
    const text = (value: SettingValueDto | null) => valueText(value, 'es');
    expect(text(null)).toBe('Sin valor todavía');
    expect(text({ kind: 'megabytes', value: 4096 })).toBe('4 GB');
    expect(text({ kind: 'chunks', value: 12 })).toBe('12 chunks');
    expect(text({ kind: 'frames_per_second', value: 120 })).toBe('120 FPS');
    expect(text({ kind: 'frames_per_second', value: 260 })).toBe('Sin límite');
    expect(text({ kind: 'particles', value: 'decreased' })).toBe('Menos');
    expect(text({ kind: 'graphics', value: 'fast' })).toBe('Rápidos');
    expect(text({ kind: 'jvm_arguments', value: [] })).toBe('Ninguno');
    expect(text({ kind: 'jvm_arguments', value: ['-XX:+UseG1GC', '-Xss1M'] })).toBe('-XX:+UseG1GC -Xss1M');
    expect(text({ kind: 'mod_recipe', value: 'smooth-performance' })).toBe('Mods de rendimiento');
  });

  it('translates the reason with its values', () => {
    setLocale('es');
    expect(reasonText({ key: 'tuning.tier.memory_low', params: { memory_gb: '4' } })).toContain('4 GB de RAM');
    setLocale('en');
    expect(valueText({ kind: 'frames_per_second', value: 260 }, 'en')).toBe('Unlimited');
    setLocale('es');
  });
});
