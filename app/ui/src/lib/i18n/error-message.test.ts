import { describe, expect, it } from 'vitest';

import en from './en.json';
import es from './es.json';
import { errorMessage, isRetryable } from './error-message';
import { t } from './index';

describe('errorMessage', () => {
  it('translates a known code with its params', () => {
    const error = { code: 'instance.name_too_long', params: { max: '32' } };
    expect(errorMessage(error)).toBe(t('instance.name_too_long', { max: '32' }));
    expect(errorMessage(error)).toContain('32');
  });

  it('names the space when a player name has one, instead of an empty character', () => {
    const message = errorMessage({ code: 'account.name_invalid_character', params: { character: ' ' } });
    expect(message).toBe(t('account.name_has_space'));
    expect(message).not.toContain('()');
  });

  it('keeps the character in the message when it can be seen', () => {
    expect(errorMessage({ code: 'account.name_invalid_character', params: { character: 'ñ' } })).toContain('ñ');
  });

  it('falls back to the generic message for an unknown code', () => {
    const message = errorMessage({ code: 'something.new', params: {} });
    expect(message).toBe(t('app.unknown_error'));
    expect(message).not.toContain('something.new');
  });
});

describe('isRetryable', () => {
  it('offers a retry for network failures', () => {
    expect(isRetryable({ code: 'catalog.unreachable', params: {} })).toBe(true);
  });

  it('offers a retry when Modrinth or the loader service cannot be reached or asks to wait', () => {
    for (const code of ['mods.source_unreachable', 'mods.source_busy', 'loader.unreachable']) {
      expect(isRetryable({ code, params: {} }), code).toBe(true);
    }
  });

  it('does not offer a retry for a validation error', () => {
    expect(isRetryable({ code: 'instance.name_empty', params: {} })).toBe(false);
  });
});

describe('error messages of the network, the files and the game', () => {
  // A failure the player did not cause must say what happens next: a second sentence with the way out.
  const FAMILIES = /^(catalog|network|version|loader|download|assets|runtime|natives|launch|process|storage)\./;
  const SAYS_WHAT_TO_DO = /[.!?]\s+\S/;

  for (const [language, dictionary] of Object.entries({ es, en })) {
    it(`tells the player what to do in every ${language} message`, () => {
      const lacking = Object.entries(dictionary)
        .filter(([key, text]) => FAMILIES.test(key) && !SAYS_WHAT_TO_DO.test(text))
        .map(([key]) => key);
      expect(lacking).toEqual([]);
    });
  }
});
