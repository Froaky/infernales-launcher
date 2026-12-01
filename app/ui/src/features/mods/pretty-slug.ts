/** A mod slug as words (`xaeros-minimap` becomes `Xaeros Minimap`), for a recipe, which only knows slugs. */
export function prettySlug(slug: string): string {
  return slug
    .split(/[-_]/)
    .filter((word) => word.length > 0)
    .map((word) => word.charAt(0).toUpperCase() + word.slice(1))
    .join(' ');
}
