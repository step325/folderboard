import { el } from "./dom"
import { daysUntil, deadlineText, dueText, orderOpen, orderSections, pace, trendText } from "../plasmoid/contents/code/model.mjs"
import type { Board, Item, Metrics, Section, Text } from "./types"

export type Toggle = (item: Item) => void

/** Recap, schedule and sections of a board. */
export function renderBoard(board: Board, metrics: Metrics, today: string, t: Text, toggle: Toggle): HTMLElement {
  const sections = orderSections(board).filter((s) => s.items.length > 0 || s.archived > 0)
  return el(
    "main",
    { class: "content", tabindex: "0" },
    board.recap !== "" && el("p", { class: "recap" }, board.recap),
    renderSchedule(metrics, t),
    ...sections.map((s) => renderSection(s, today, t, toggle)),
    sections.length === 0 && el("p", { class: "hint" }, t.empty),
  )
}

/** One track: the fill is work done, the notch is time used. */
function renderSchedule(m: Metrics, t: Text): HTMLElement | null {
  const left = deadlineText(m.days_left, t)
  if (m.percent === null && left === null) return null
  const words = trendText(m.gap, t)
  const box = el("section", { class: `schedule ${pace(m.gap)}` })
  const figures = el(
    "p",
    { class: "figures" },
    m.percent !== null && el("strong", {}, `${m.percent}%`),
    left !== null && el("span", { class: (m.days_left ?? 0) < 0 ? "late" : "" }, left),
  )
  box.append(figures)
  if (m.percent !== null) {
    const fill = el("i", { class: "fill" })
    fill.style.setProperty("--at", `${m.percent}%`)
    const track = el("div", { class: "track", role: "img", "aria-label": t.barLabel(m.percent, m.time_percent) }, fill)
    if (m.time_percent !== null) {
      const notch = el("i", { class: "notch" })
      notch.style.setProperty("--at", `${m.time_percent}%`)
      track.append(notch)
    }
    box.append(track)
  }
  if (words !== null) box.append(el("p", { class: "trend" }, words))
  return box
}

function renderSection(s: Section, today: string, t: Text, toggle: Toggle): HTMLElement {
  const open = orderOpen(s.items, today)
  const done = s.items.filter((i) => i.state === "done")
  const count = done.length + s.archived
  const box = el("section", { class: `group ${s.role}` }, el("h2", {}, t.roles[s.role] || s.heading))
  if (open.length > 0) box.append(el("ul", {}, ...open.map((i) => renderItem(i, today, t, toggle))))
  else box.append(el("p", { class: "hint" }, t.allDone))
  if (done.length > 0) {
    const list = el("ul", {}, ...done.map((i) => renderItem(i, today, t, toggle)))
    const details = el("details", { "data-key": s.heading }, el("summary", {}, t.done(count)), list)
    box.append(details)
  } else if (count > 0) {
    box.append(el("p", { class: "hint" }, t.done(count)))
  }
  return box
}

function renderItem(item: Item, today: string, t: Text, toggle: Toggle): HTMLElement {
  const check = el("input", { type: "checkbox", checked: item.state === "done" })
  check.addEventListener("change", () => {
    check.disabled = true
    toggle(item)
  })
  const partial = item.state === "doing" && item.percent !== null
  const row = el("li", { class: item.state }, el("label", {}, check, el("span", { class: "text" }, item.text)))
  const facts = [
    item.state === "blocked" && el("span", { class: "tag" }, t.blocked),
    partial && el("span", {}, `${item.percent}%`),
    item.due !== null && item.state !== "done" && renderDue(item.due, today, t),
  ].filter((f): f is HTMLElement => f !== false)
  if (facts.length > 0) row.append(el("p", { class: "facts" }, ...facts))
  if (partial) {
    const bar = el("div", { class: "mini" }, el("i", { class: "fill" }))
    bar.style.setProperty("--at", `${item.percent}%`)
    row.append(bar)
  }
  return row
}

function renderDue(due: string, today: string, t: Text): HTMLElement {
  const days = daysUntil(due, today)
  return el("time", { datetime: due, title: due, class: days < 0 ? "late" : days <= 2 ? "soon" : "" }, dueText(days, t))
}
