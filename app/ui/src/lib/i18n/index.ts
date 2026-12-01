import en from './en.json';
import es from './es.json';

import { getLocale, setLocale, type Locale } from './locale.svelte';

export { getLocale, setLocale, type Locale };

type Params = Readonly<Record<string, string | number>>;

const DICTIONARIES: Record<Locale, Readonly<Record<string, string>>> = { es, en };

/**
 * Translates a key into the current language, filling `{placeholders}` from `params`.
 * An unknown key is returned as is, so a missing translation is visible instead of blank.
 */
export function t(key: string, params: Params = {}): string {
  const template = DICTIONARIES[getLocale()][key] ?? key;
  return template.replace(/\{(\w+)\}/g, (placeholder, name: string) =>
    String(params[name] ?? placeholder),
  );
}

/** Whether the current language has a translation for `key`. */
export function hasTranslation(key: string): boolean {
  return key in DICTIONARIES[getLocale()];
}
