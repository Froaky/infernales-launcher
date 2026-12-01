const MB_PER_GB = 1024;
const BYTES_PER_MB = 1024 * 1024;
const SECONDS_PER_MINUTE = 60;
const SECONDS_PER_HOUR = 3600;
const SECONDS_PER_DAY = 86_400;
const DAYS_PER_WEEK = 7;
const DAYS_PER_MONTH = 30;

/** Memory as the player thinks of it: `4 GB` from a gigabyte up, `512 MB` below. */
export function formatMemory(megabytes: number, locale: string): string {
  const format = (value: number) => new Intl.NumberFormat(locale, { maximumFractionDigits: 1 }).format(value);
  return megabytes >= MB_PER_GB ? `${format(megabytes / MB_PER_GB)} GB` : `${format(megabytes)} MB`;
}

/** Bytes as megabytes with one decimal, for the download counter. */
export function formatMegabytes(bytes: number, locale: string): string {
  const value = new Intl.NumberFormat(locale, { maximumFractionDigits: 1, minimumFractionDigits: 1 }).format(
    bytes / BYTES_PER_MB,
  );
  return `${value} MB`;
}

/**
 * "2 hours ago", "yesterday", "3 weeks ago" in the given language.
 * @param epochSeconds When it happened, in seconds since the Unix epoch.
 * @param nowSeconds The current time in the same unit; passed in so the result is deterministic.
 */
export function formatTimeAgo(epochSeconds: number, nowSeconds: number, locale: string): string {
  const formatter = new Intl.RelativeTimeFormat(locale, { numeric: 'auto' });
  const elapsed = Math.max(0, nowSeconds - epochSeconds);
  if (elapsed < SECONDS_PER_MINUTE) return formatter.format(0, 'second');
  if (elapsed < SECONDS_PER_HOUR) return formatter.format(-Math.floor(elapsed / SECONDS_PER_MINUTE), 'minute');
  if (elapsed < SECONDS_PER_DAY) return formatter.format(-Math.floor(elapsed / SECONDS_PER_HOUR), 'hour');
  const days = Math.floor(elapsed / SECONDS_PER_DAY);
  if (days < DAYS_PER_WEEK) return formatter.format(-days, 'day');
  if (days < DAYS_PER_MONTH) return formatter.format(-Math.floor(days / DAYS_PER_WEEK), 'week');
  return formatter.format(-Math.floor(days / DAYS_PER_MONTH), 'month');
}

const BYTES_PER_KB = 1024;

/** A file size the way a person reads it: `340 KB` below a megabyte, `1.2 MB` from there up. */
export function formatSize(bytes: number, locale: string): string {
  if (bytes < BYTES_PER_MB) {
    const kilobytes = new Intl.NumberFormat(locale, { maximumFractionDigits: 0 }).format(Math.max(1, Math.round(bytes / BYTES_PER_KB)));
    return `${kilobytes} KB`;
  }
  return formatMegabytes(bytes, locale);
}

/** A big count in short form: `54 M`, `12 mil`; plain below a thousand. */
export function formatCount(count: number, locale: string): string {
  return new Intl.NumberFormat(locale, { notation: 'compact', maximumFractionDigits: 1 }).format(count);
}
