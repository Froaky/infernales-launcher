import { describe, expect, it } from 'vitest';

import { errorField } from './error-field';

describe('errorField', () => {
  it('puts name errors next to the name', () => {
    for (const code of ['instance.name_empty', 'instance.name_too_long', 'instance.name_invalid_character', 'instance.name_reserved']) {
      expect(errorField(code)).toBe('name');
    }
  });

  it('puts the memory error next to the memory', () => {
    expect(errorField('instance.invalid_memory')).toBe('memory');
  });

  it('puts the error of memory above what the computer has next to the memory', () => {
    expect(errorField('instance.memory_above_computer')).toBe('memory');
  });

  it('puts version errors next to the version list', () => {
    expect(errorField('version.invalid_id')).toBe('version');
  });

  it('puts account errors next to the player name', () => {
    expect(errorField('account.name_length')).toBe('player');
    expect(errorField('account.name_invalid_character')).toBe('player');
  });

  it('puts loader errors next to the mods option', () => {
    expect(errorField('loader.unreachable')).toBe('loader');
    expect(errorField('loader.unsupported_version')).toBe('loader');
  });

  it('shows anything else as a general error', () => {
    expect(errorField('storage.failed')).toBe('general');
    expect(errorField('something.new')).toBe('general');
  });
});
