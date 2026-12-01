/** The languages of the interface. The same two the core accepts (`LanguageDto`). */
export type Locale = 'es' | 'en';

/** Spanish when the system language is Spanish, English otherwise. */
function detectLocale(): Locale {
  return navigator.language.toLowerCase().startsWith('es') ? 'es' : 'en';
}

// A reactive value: every `t()` call made while rendering reads it, so changing the language
// redraws the screens without reloading anything.
let locale = $state<Locale>(detectLocale());

/** The language the interface is showing now. */
export function getLocale(): Locale {
  return locale;
}

/** Changes the language of the interface at once. */
export function setLocale(next: Locale): void {
  locale = next;
  if (typeof document !== 'undefined') document.documentElement.lang = next;
}
