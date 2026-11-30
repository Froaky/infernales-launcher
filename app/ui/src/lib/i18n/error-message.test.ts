import { describe, expect, it } from 'vitest';

import { errorMessage, isRetryable } from './error-message';
import { t } from './index';

describe('errorMessage', () => {
  it('translates a known code with its params', () => {
    const error = { code: 'instance.name_too_long', params: { max: '32' } };
    expect(errorMessage(error)).toBe(t('instance.name_too_long', { max: '32' }));
    expect(errorMessage(error)).toContain('32');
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

  it('does not offer a retry for a validation error', () => {
    expect(isRetryable({ code: 'instance.name_empty', params: {} })).toBe(false);
  });
});
