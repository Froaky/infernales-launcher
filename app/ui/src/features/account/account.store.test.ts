import { describe, expect, it, vi } from 'vitest';

import { ApiError } from '../../lib/api';
import { AccountStore, type AccountApi } from './account.store.svelte';

const STEVE = { name: 'Steve', uuid: '00000000-0000-3000-8000-000000000000' };

function failing(code: string, params: Record<string, string> = {}): () => Promise<never> {
  return async () => {
    throw new ApiError(code, params);
  };
}

function fakeApi(overrides: Partial<AccountApi> = {}): AccountApi {
  return {
    getAccount: async () => null,
    setAccount: async (name) => ({ ...STEVE, name }),
    ...overrides,
  };
}

describe('AccountStore', () => {
  it('loads the saved account', async () => {
    const store = new AccountStore(fakeApi({ getAccount: async () => STEVE }));
    await store.load();
    expect(store.account).toEqual(STEVE);
  });

  it('keeps the error when the account cannot be read', async () => {
    const store = new AccountStore(fakeApi({ getAccount: failing('account.corrupt') }));
    await store.load();
    expect(store.account).toBeNull();
    expect(store.loadError?.code).toBe('account.corrupt');
  });

  it('saves the trimmed name, closes the dialog and runs the follow-up', async () => {
    const setAccount = vi.fn(async (name: string) => ({ ...STEVE, name }));
    const store = new AccountStore(fakeApi({ setAccount }));
    const followUp = vi.fn();
    store.openDialog(followUp);
    await store.save('  Alex ');
    expect(setAccount).toHaveBeenCalledWith('Alex');
    expect(store.account?.name).toBe('Alex');
    expect(store.isDialogOpen).toBe(false);
    expect(followUp).toHaveBeenCalledOnce();
  });

  it('keeps the dialog open and shows the core error when the name is invalid', async () => {
    const store = new AccountStore(
      fakeApi({ setAccount: failing('account.name_length', { min: '3', max: '16' }) }),
    );
    const followUp = vi.fn();
    store.openDialog(followUp);
    await store.save('ab');
    expect(store.isDialogOpen).toBe(true);
    expect(store.saveError?.code).toBe('account.name_length');
    expect(followUp).not.toHaveBeenCalled();
  });

  it('forgets the follow-up when the player cancels', async () => {
    const store = new AccountStore(fakeApi());
    const followUp = vi.fn();
    store.openDialog(followUp);
    store.closeDialog();
    store.openDialog();
    await store.save('Alex');
    expect(followUp).not.toHaveBeenCalled();
  });
});
