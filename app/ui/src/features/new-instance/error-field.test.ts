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

  it('shows anything else as a general error', () => {
    expect(errorField('storage.failed')).toBe('general');
    expect(errorField('something.new')).toBe('general');
  });
});
