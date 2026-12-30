import { invoke } from "@tauri-apps/api/core"
import { getCurrentWindow } from "@tauri-apps/api/window"
import { el } from "./dom"
import { textFor } from "../plasmoid/contents/code/text.mjs"
import type { AppError, View } from "./types"
import { renderWidget, type Handlers } from "./widget"

const root = document.querySelector<HTMLElement>("#app")
const t = textFor(navigator.language)
document.documentElement.lang = navigator.language
let current: View = { folder: null, color: "manila", today: "", board: null, metrics: null }

function isAppError(e: unknown): e is AppError {
  return typeof e === "object" && e !== null && "code" in e && "message" in e
}

function draw(notice = ""): void {
  if (root) renderWidget(root, current, t, handlers, notice)
}

/** Runs a command that returns the new state. After an error, shows it over fresh data. */
async function run(command: string, args?: Record<string, unknown>): Promise<void> {
  try {
    const next = await invoke<View | null>(command, args)
    if (next) current = next
    draw()
  } catch (e) {
    const notice = isAppError(e) ? (e.code === "stale" ? t.stale : e.message) : String(e)
    current = await invoke<View>("state").catch(() => current)
    draw(notice)
  }
}

const handlers: Handlers = {
  toggle: (item) => void run("toggle", { line: item.line, text: item.text }),
  chooseFolder: () => void run("choose_folder"),
  createBoard: () => void run("create_board"),
  openBoard: () => void run("open_board"),
  addWidget: () => void run("add_widget"),
  removeWidget: () => void run("remove_widget"),
  setColor: (color) => void run("set_color", { color }),
}

const grip = el("div", { class: "grip", "aria-hidden": "true" })
grip.addEventListener("mousedown", () => void getCurrentWindow().startResizeDragging("SouthEast"))
document.body.append(grip)

await getCurrentWindow().listen("board-changed", () => void run("state"))
await run("state")
