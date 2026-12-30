import { beforeEach, expect, test, vi } from "vitest"
import { daysUntil, orderOpen, pace } from "../plasmoid/contents/code/model.mjs"
import { textFor } from "../plasmoid/contents/code/text.mjs"
import type { Item, View } from "./types"
import { renderWidget, type Handlers } from "./widget"

const item = (text: string, over: Partial<Item> = {}): Item => ({ line: 1, state: "todo", text, percent: null, due: null, ...over })
const noop = () => {}
const handlers: Handlers = { toggle: noop, chooseFolder: noop, createBoard: noop, openBoard: noop, addWidget: noop, removeWidget: noop, setColor: noop }

function sample(): View {
  return {
    folder: "C:\\Work\\harbour",
    color: "teal",
    today: "2027-01-04",
    board: {
      title: "Harbour Café", recap: "Menu online.", start: "2026-12-20", due: "2027-01-20",
      sections: [
        { heading: "Task", role: "task", archived: 2, items: [item("Menu", { state: "done" }), item("Payments", { state: "doing", percent: 60, due: "2027-01-02" })] },
        { heading: "Me", role: "me", archived: 0, items: [item("<img src=x onerror=alert(1)>")] },
      ],
    },
    metrics: { percent: 60, done: 3, total: 5, days_left: 16, time_percent: 48, gap: 12, overdue: 1, blocked: 0 },
  }
}

let root: HTMLElement
beforeEach(() => {
  document.body.innerHTML = '<div id="r"></div>'
  root = document.querySelector<HTMLElement>("#r") ?? document.body
})
const draw = (view: View, on: Partial<Handlers> = {}, language = "en-GB") => renderWidget(root, view, textFor(language), { ...handlers, ...on })

test("shows people's items first, then tasks, with schedule and lateness", () => {
  draw(sample())
  expect([...root.querySelectorAll("h2")].map((h) => h.textContent)).toEqual(["For you", "Tasks"])
  expect(root.querySelector(".trend")?.textContent).toBe("12 points ahead of schedule")
  expect(root.querySelector("time")?.textContent).toBe("2 days late")
  expect(root.querySelector("summary")?.textContent).toBe("3 finished")
})

test("board text is never interpreted as HTML", () => {
  draw(sample())
  expect(root.querySelector("img")).toBeNull()
  expect(root.textContent).toContain("<img src=x")
})

test("ticking an item reports it once and blocks a second click", () => {
  const toggle = vi.fn()
  draw(sample(), { toggle })
  const box = root.querySelector<HTMLInputElement>(".me input")
  box?.click()
  box?.click()
  expect(toggle).toHaveBeenCalledTimes(1)
})

test("a refresh keeps opened lists open", () => {
  draw(sample())
  root.querySelector("details")?.setAttribute("open", "")
  draw(sample())
  expect(root.querySelector("details")?.open).toBe(true)
})

test("empty states offer the next step in the user's language", () => {
  const chooseFolder = vi.fn()
  const blank: View = { ...sample(), folder: null, board: null, metrics: null }
  draw(blank, { chooseFolder }, "it-IT")
  const go = root.querySelector<HTMLButtonElement>(".primary")
  expect(go?.textContent).toBe("Scegli cartella")
  go?.click()
  expect(chooseFolder).toHaveBeenCalled()
  draw({ ...blank, folder: "/work/harbour" })
  expect(root.querySelector("h1")?.textContent).toBe("harbour")
  expect(root.querySelector(".primary")?.textContent).toBe("Create BOARD.md")
})

test("menu opens, closes with Escape or a click elsewhere, and changes colour", () => {
  const setColor = vi.fn()
  draw(sample(), { setColor })
  const more = root.querySelector<HTMLButtonElement>(".more")
  more?.click()
  root.querySelector(".menu")?.dispatchEvent(new KeyboardEvent("keydown", { key: "Escape" }))
  expect(root.querySelector(".menu")).toBeNull()
  more?.click()
  root.querySelector(".menu")?.dispatchEvent(new Event("pointerdown", { bubbles: true }))
  expect(root.querySelector(".menu")).not.toBeNull()
  root.querySelector(".content")?.dispatchEvent(new Event("pointerdown", { bubbles: true }))
  expect(root.querySelector(".menu")).toBeNull()
  more?.click()
  window.dispatchEvent(new Event("blur"))
  expect(root.querySelector(".menu")).toBeNull()
  more?.click()
  root.querySelector<HTMLButtonElement>(".swatch.coral")?.click()
  expect(setColor).toHaveBeenCalledWith("coral")
})

test("ordering, days and pace", () => {
  const items = [item("todo", { line: 1 }), item("blocked", { line: 2, state: "blocked" }), item("late", { line: 3, due: "2027-01-01" }), item("doing", { line: 4, state: "doing" })]
  expect(orderOpen(items, "2027-01-04").map((i) => i.text)).toEqual(["late", "doing", "blocked", "todo"])
  expect(daysUntil("2027-03-29", "2027-03-27")).toBe(2)
  expect([pace(null), pace(4), pace(5), pace(-9)]).toEqual(["none", "even", "ahead", "behind"])
})
