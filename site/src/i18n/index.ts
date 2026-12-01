import { withBase } from "../site";
import es from "./es.json";
import en from "./en.json";

export type Lang = "es" | "en";
export type Messages = typeof es;

export const LANGS: readonly Lang[] = ["es", "en"];

// `en.json` is checked against the shape of `es.json` at build time.
const messages: Record<Lang, Messages> = { es, en };

/** Returns the translation table for a language. */
export function getMessages(lang: Lang): Messages {
  return messages[lang];
}

/** Path of the home page for a language, with the folder of the site: Spanish lives at the root. */
export function homePath(lang: Lang): string {
  return withBase(lang === "es" ? "/" : "/en/");
}

/** Path of the privacy policy page for a language, with the folder of the site. */
export function privacyPath(lang: Lang): string {
  return withBase(lang === "es" ? "/privacidad/" : "/en/privacy/");
}

/** Fills the `{name}` placeholders of a translation. */
export function fill(text: string, values: Record<string, string>): string {
  return text.replace(/\{(\w+)\}/g, (placeholder, name: string) => values[name] ?? placeholder);
}
