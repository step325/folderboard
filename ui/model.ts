import type { Board, Item, Section, Role } from "./types"

/** Whole days from `today` to `date`, both `YYYY-MM-DD`. */
export function daysUntil(date: string, today: string): number {
  return Math.round((Date.parse(date) - Date.parse(today)) / 86_400_000)
}

const ROLE_ORDER: Record<Role, number> = { me: 0, client: 1, task: 2, other: 3 }

/** What waits on people first, then the work itself. */
export function orderSections(board: Board): Section[] {
  return [...board.sections].sort((a, b) => ROLE_ORDER[a.role] - ROLE_ORDER[b.role])
}

const STATE_ORDER = { doing: 0, blocked: 1, todo: 2, done: 3 }

/** Open items: overdue first, then in progress, blocked, to do; file order otherwise. */
export function orderOpen(items: Item[], today: string): Item[] {
  const late = (i: Item) => (i.due !== null && i.due < today ? 0 : 1)
  return items
    .filter((i) => i.state !== "done")
    .sort((a, b) => late(a) - late(b) || STATE_ORDER[a.state] - STATE_ORDER[b.state] || a.line - b.line)
}

export type Pace = "none" | "ahead" | "even" | "behind"

/** Differences under five points are noise, not a trend. */
export function pace(gap: number | null): Pace {
  if (gap === null) return "none"
  if (Math.abs(gap) < 5) return "even"
  return gap > 0 ? "ahead" : "behind"
}
