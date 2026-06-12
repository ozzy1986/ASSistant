export const PROJECT_COLORS = [
  '#6366f1',
  '#8b5cf6',
  '#a855f7',
  '#d946ef',
  '#ec4899',
  '#f43f5e',
  '#ef4444',
  '#f97316',
  '#f59e0b',
  '#eab308',
  '#84cc16',
  '#22c55e',
  '#10b981',
  '#14b8a6',
  '#06b6d4',
  '#0ea5e9',
  '#3b82f6',
  '#64748b',
  '#78716c',
  '#92400e',
  '#15803d',
  '#1e40af',
  '#7e22ce',
  '#9f1239',
] as const;

/** Picks a random preset color not used by existing projects. */
export function pickFreeProjectColor(usedColors: string[]): string {
  const used = new Set(usedColors.map((c) => c.toLowerCase()));
  const free = PROJECT_COLORS.filter((c) => !used.has(c.toLowerCase()));
  const pool = free.length > 0 ? free : PROJECT_COLORS;
  return pool[Math.floor(Math.random() * pool.length)];
}
