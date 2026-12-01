import { describe, expect, it } from 'vitest';

import type { InstanceSettingsDto } from '../generated/InstanceSettingsDto';
import type { UiError } from '../generated/UiError';
import { MockEvents, MockFailures } from './mock-backend';
import { MockCore } from './mock-core';
import { MOCK_LIMITS } from './mock-data';

const SURVIVAL = '3f9a0c1d2e4b5a69';
const VALID: InstanceSettingsDto = { memory_mb: 2048, jvm_arguments: [], display: { mode: 'game_default' } };

function newCore(): MockCore {
  return new MockCore(new MockEvents(), new MockFailures());
}

/** The code and params of the error `action` throws, or `undefined` when it does not throw. */
function failureOf(action: () => unknown): UiError | undefined {
  try {
    action();
  } catch (failure) {
    return failure as UiError;
  }
  return undefined;
}

function update(core: MockCore, changes: Partial<InstanceSettingsDto>) {
  return () => core.run('update_instance_settings', { instance_id: SURVIVAL, settings: { ...VALID, ...changes } });
}

describe('the simulated core: instance settings', () => {
  it('saves valid settings together', () => {
    const core = newCore();
    const settings: InstanceSettingsDto = {
      memory_mb: 3072,
      jvm_arguments: ['  -XX:+UseG1GC  ', '-Dfoo=a b'],
      display: { mode: 'window', width: 1280, height: 720 },
    };
    const saved = core.run('update_instance_settings', { instance_id: SURVIVAL, settings });
    expect(saved).toMatchObject({ memory_mb: 3072, jvm_arguments: ['-XX:+UseG1GC', '-Dfoo=a b'], display: settings.display });
  });

  it('rejects memory outside the range and above what the computer can give', () => {
    const core = newCore();
    expect(failureOf(update(core, { memory_mb: 100 }))?.code).toBe('instance.invalid_memory');
    expect(failureOf(update(core, { memory_mb: MOCK_LIMITS.max_memory_mb + 256 }))).toEqual({
      code: 'instance.memory_above_computer',
      params: { max: String(MOCK_LIMITS.max_memory_mb) },
    });
  });

  it.each([
    [[''], 'instance.jvm_argument_empty'],
    [['-Xmx4G'], 'instance.jvm_argument_memory'],
    [['-Xms1G'], 'instance.jvm_argument_memory'],
    [['a\nb'], 'instance.jvm_argument_control_character'],
    [['x'.repeat(257)], 'instance.jvm_argument_too_long'],
    [Array.from({ length: 33 }, (_, index) => `-Dn${index}=1`), 'instance.jvm_too_many_arguments'],
  ])('rejects the JVM arguments %j with %s', (jvm_arguments, code) => {
    expect(failureOf(update(newCore(), { jvm_arguments }))?.code).toBe(code);
  });

  it('rejects a window side out of range', () => {
    const display = { mode: 'window', width: 100, height: 720 } as const;
    expect(failureOf(update(newCore(), { display }))).toEqual({
      code: 'instance.invalid_resolution',
      params: { min: '320', max: '16384' },
    });
  });

  it('refuses to change an instance that is installing or playing', () => {
    const core = newCore();
    core.run('set_account', { name: 'Steve' });
    core.run('play_instance', { instance_id: SURVIVAL });
    expect(failureOf(update(core, {}))).toEqual({ code: 'operation.already_running', params: { instance_id: SURVIVAL } });
    expect(failureOf(() => core.run('rename_instance', { instance_id: SURVIVAL, name: 'Otro' }))?.code).toBe('operation.already_running');
    expect(failureOf(() => core.run('duplicate_instance', { instance_id: SURVIVAL, name: 'Copia' }))?.code).toBe('operation.already_running');
  });
});

describe('the simulated core: rename, duplicate and folders', () => {
  it('renames and validates the name like creating does', () => {
    const core = newCore();
    expect(core.run('rename_instance', { instance_id: SURVIVAL, name: '  Nuevo  ' })).toMatchObject({ name: 'Nuevo' });
    expect(failureOf(() => core.run('rename_instance', { instance_id: SURVIVAL, name: '' }))?.code).toBe('instance.name_empty');
    expect(failureOf(() => core.run('rename_instance', { instance_id: SURVIVAL, name: 'a/b' }))?.code).toBe('instance.name_invalid_character');
    expect(failureOf(() => core.run('rename_instance', { instance_id: SURVIVAL, name: 'CON' }))?.code).toBe('instance.name_reserved');
  });

  it('duplicates under a new id with the same settings and no last played', () => {
    const core = newCore();
    const copy = core.run('duplicate_instance', { instance_id: SURVIVAL, name: 'Copia' });
    expect(copy.id).not.toBe(SURVIVAL);
    expect(copy).toMatchObject({ name: 'Copia', last_played: null, version: '1.20.1' });
    expect(core.run('list_instances', {})).toHaveLength(4);
  });

  it('knows which folders exist', () => {
    const core = newCore();
    expect(core.run('open_instance_folder', { instance_id: SURVIVAL, kind: 'logs' })).toBeNull();
    expect(failureOf(() => core.run('open_instance_folder', { instance_id: 'ffff', kind: 'game' }))?.code).toBe('instance.not_found');
  });

  it('fails to update an unknown instance', () => {
    const core = newCore();
    expect(failureOf(() => core.run('update_instance_settings', { instance_id: 'ffff', settings: VALID }))?.code).toBe('instance.not_found');
  });
});
