// Shared by the app (TypeScript) and the Plasma widget (QML): keep it free of imports.

/**
 * @typedef {import("../../../ui/types").Board} Board
 * @typedef {import("../../../ui/types").Item} Item
 * @typedef {import("../../../ui/types").Section} Section
 */

/**
 * Whole days from `today` to `date`, both `YYYY-MM-DD`.
 * @param {string} date
 * @param {string} today
 */
export function daysUntil(date, today) {
  return Math.round((Date.parse(date) - Date.parse(today)) / 86_400_000)
}

const ROLE_ORDER = { me: 0, client: 1, task: 2, other: 3 }

/**
 * What waits on people first, then the work itself.
 * @param {Board} board
 * @returns {Section[]}
 */
export function orderSections(board) {
  return board.sections.slice().sort((a, b) => ROLE_ORDER[a.role] - ROLE_ORDER[b.role])
}

const STATE_ORDER = { doing: 0, blocked: 1, todo: 2, done: 3 }

/**
 * Open items: overdue first, then in progress, blocked, to do; file order otherwise.
 * @param {Item[]} items
 * @param {string} today
 * @returns {Item[]}
 */
export function orderOpen(items, today) {
  /** @param {Item} i */
  const late = (i) => (i.due !== null && i.due < today ? 0 : 1)
  return items
    .filter((i) => i.state !== "done")
    .sort((a, b) => late(a) - late(b) || STATE_ORDER[a.state] - STATE_ORDER[b.state] || a.line - b.line)
}

/**
 * Differences under five points are noise, not a trend.
 * @param {number | null} gap
 * @returns {"none" | "ahead" | "even" | "behind"}
 */
export function pace(gap) {
  if (gap === null) return "none"
  if (Math.abs(gap) < 5) return "even"
  return gap > 0 ? "ahead" : "behind"
}

/**
 * Project deadline in words, or null without one.
 * @param {number | null} days
 * @param {{ projectLate: (d: number) => string, projectDue: (d: number) => string }} t
 */
export function deadlineText(days, t) {
  if (days === null) return null
  return days < 0 ? t.projectLate(-days) : t.projectDue(days)
}

/**
 * Item deadline in words.
 * @param {number} days
 * @param {{ late: (d: number) => string, dueIn: (d: number) => string, dueToday: string }} t
 */
export function dueText(days, t) {
  if (days < 0) return t.late(-days)
  return days === 0 ? t.dueToday : t.dueIn(days)
}

/**
 * Schedule trend in words, or null when there is none.
 * @param {number | null} gap
 * @param {{ onTrack: string, ahead: (n: number) => string, behind: (n: number) => string }} t
 */
export function trendText(gap, t) {
  const points = Math.abs(gap ?? 0)
  return { none: null, even: t.onTrack, ahead: t.ahead(points), behind: t.behind(points) }[pace(gap)]
}
