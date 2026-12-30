import { renderBoard } from "./board"
import { button, el } from "./dom"
import { renderMenu, type Actions } from "./menu"
import type { Item, Text, View } from "./types"

export interface Handlers extends Actions {
  toggle: (item: Item) => void
}

/** Draws the whole widget into `root`, keeping scroll position and open lists. */
export function renderWidget(root: HTMLElement, view: View, t: Text, on: Handlers, notice = ""): void {
  const scroll = root.querySelector(".content")?.scrollTop ?? 0
  const opened = new Set([...root.querySelectorAll<HTMLElement>("details[open]")].map((d) => d.dataset.key))
  const name = view.board?.title || view.folder?.split(/[\\/]/).filter(Boolean).pop() || "Folderboard"
  const folder = el("article", { class: `folder ${view.color}` }, header(name, view, t, on), notice !== "" && message(notice, t), body(view, t, on))
  root.replaceChildren(folder)
  for (const d of root.querySelectorAll<HTMLDetailsElement>("details")) d.open = opened.has(d.dataset.key)
  const content = root.querySelector(".content")
  if (content) content.scrollTop = scroll
}

function message(text: string, t: Text): HTMLElement {
  const box = el("p", { class: "notice", role: "alert" }, text)
  box.append(button("×", () => box.remove(), { "aria-label": t.close }))
  return box
}

function header(name: string, view: View, t: Text, on: Handlers): HTMLElement {
  const box = el("header", { "data-tauri-drag-region": true })
  const title = el("h1", { "data-tauri-drag-region": true, title: view.folder ?? "" }, name)
  const outside = (e: Event) => {
    if (!(e.target instanceof Node && box.contains(e.target))) close()
  }
  const close = () => {
    document.removeEventListener("pointerdown", outside)
    window.removeEventListener("blur", close)
    box.querySelector(".menu")?.remove()
    more.setAttribute("aria-expanded", "false")
    more.focus()
  }
  const open = () => {
    box.append(renderMenu(t, view.color, view.board !== null, on, close))
    more.setAttribute("aria-expanded", "true")
    document.addEventListener("pointerdown", outside)
    window.addEventListener("blur", close)
    box.querySelector<HTMLElement>(".menu button")?.focus()
  }
  const more = button("", () => (box.querySelector(".menu") ? close() : open()), {
    class: "more",
    "aria-label": t.menu,
    "aria-expanded": "false",
  })
  more.append(el("i"), el("i"), el("i"))
  box.append(el("div", { class: "tab", "data-tauri-drag-region": true }, title), more)
  return box
}

function body(view: View, t: Text, on: Handlers): HTMLElement {
  if (view.board && view.metrics) return renderBoard(view.board, view.metrics, view.today, t, on.toggle)
  const [title, text, label, action] =
    view.folder === null
      ? [t.noFolderTitle, t.noFolder, t.choose, on.chooseFolder]
      : [t.noBoardTitle, t.noBoard, t.create, on.createBoard]
  return el(
    "main",
    { class: "content start" },
    el("h2", {}, title),
    el("p", {}, text),
    button(label, action, { class: "primary" }),
  )
}
