import type { textFor } from "../plasmoid/contents/code/text.mjs"

export type Text = ReturnType<typeof textFor>
export type ItemState = "todo" | "doing" | "done" | "blocked"
export type Role = "task" | "me" | "client" | "other"

export interface Item {
  line: number
  state: ItemState
  text: string
  percent: number | null
  due: string | null
}

export interface Section {
  heading: string
  role: Role
  items: Item[]
  archived: number
}

export interface Board {
  title: string
  recap: string
  start: string | null
  due: string | null
  sections: Section[]
}

export interface Metrics {
  percent: number | null
  done: number
  total: number
  days_left: number | null
  time_percent: number | null
  gap: number | null
  overdue: number
  blocked: number
}

export interface View {
  folder: string | null
  color: string
  today: string
  board: Board | null
  metrics: Metrics | null
}

export interface AppError {
  code: "stale" | "no_board" | "no_folder" | "other"
  message: string
}
