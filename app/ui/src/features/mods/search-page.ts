/** Results per page; the core accepts up to 50, and twenty rows fit without a virtual list. */
export const PAGE_SIZE = 20;

/** How many pages `total` results make. */
export function pageCount(total: number): number {
  return Math.ceil(total / PAGE_SIZE);
}

/** The "from X to Y of Z" of a page, 1-based; `null` when there are no results. */
export function pageRange(page: number, total: number): { from: number; to: number; total: number } | null {
  if (total <= 0) return null;
  return { from: page * PAGE_SIZE + 1, to: Math.min(total, (page + 1) * PAGE_SIZE), total };
}
