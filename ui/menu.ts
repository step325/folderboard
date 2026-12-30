import { button, el } from "./dom"
import type { Text } from "./types"

export const COLORS = ["manila", "teal", "coral", "violet", "sky", "moss"]

export interface Actions {
  chooseFolder: () => void
  createBoard: () => void
  openBoard: () => void
  addWidget: () => void
  removeWidget: () => void
  setColor: (color: string) => void
}

/** Menu panel; `hasBoard` hides what would have nothing to act on. */
export function renderMenu(t: Text, color: string, hasBoard: boolean, act: Actions, close: () => void): HTMLElement {
  const run = (action: () => void) => () => {
    close()
    action()
  }
  const swatches = COLORS.map((c) =>
    button("", run(() => act.setColor(c)), { class: `swatch ${c}`, "aria-label": c, "aria-pressed": String(c === color) }),
  )
  const menu = el(
    "nav",
    { class: "menu", "aria-label": t.menu },
    hasBoard && button(t.open, run(act.openBoard)),
    button(t.change, run(act.chooseFolder)),
    button(t.add, run(act.addWidget)),
    el("div", { class: "swatches", role: "group", "aria-label": t.color }, ...swatches),
    button(t.remove, run(act.removeWidget), { class: "danger", title: t.removeNote }),
  )
  menu.addEventListener("keydown", (e) => {
    if (e.key === "Escape") close()
  })
  return menu
}
