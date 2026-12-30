// Shared by the app (TypeScript) and the Plasma widget (QML): keep it free of imports.

const en = {
  roles: { me: "For you", client: "Ask the client", task: "Tasks", other: "" },
  menu: "Widget menu",
  change: "Change folder",
  open: "Open BOARD.md",
  add: "New widget",
  remove: "Remove this widget",
  removeNote: "The folder and its files stay where they are.",
  color: "Folder colour",
  noFolderTitle: "Pick a work folder",
  noFolder: "The widget shows what its BOARD.md says: tasks, deadlines, what is up to you.",
  choose: "Choose folder",
  noBoardTitle: "This folder has no board yet",
  noBoard: "Create an empty BOARD.md here. You or your agent can fill it in.",
  create: "Create BOARD.md",
  empty: "Nothing on the board yet. Add a task to BOARD.md, or ask your agent to.",
  allDone: "Everything here is done.",
  done: (/** @type {number} */ n) => (n === 1 ? "1 finished" : `${n} finished`),
  blocked: "Blocked",
  dueToday: "today",
  dueIn: (/** @type {number} */ d) => (d === 1 ? "tomorrow" : `in ${d} days`),
  late: (/** @type {number} */ d) => (d === 1 ? "1 day late" : `${d} days late`),
  projectDue: (/** @type {number} */ d) => (d === 0 ? "Due today" : d === 1 ? "1 day left" : `${d} days left`),
  projectLate: (/** @type {number} */ d) => (d === 1 ? "1 day overdue" : `${d} days overdue`),
  onTrack: "On schedule",
  ahead: (/** @type {number} */ n) => `${n} points ahead of schedule`,
  behind: (/** @type {number} */ n) => `${n} points behind schedule`,
  barLabel: (/** @type {number} */ w, /** @type {number | null} */ t) => `Work done ${w}%` + (t === null ? "" : `, time used ${t}%`),
  stale: "The board changed in the meantime. Here is the current version.",
  close: "Close",
  settingsFolder: "Folder:",
  noCommand: "The folderboard command is missing or out of date. Install the current version and the widget starts by itself.",
}

/** @type {typeof en} */
const it = {
  roles: { me: "Da fare tu", client: "Da chiedere al cliente", task: "Attività", other: "" },
  menu: "Menu del widget",
  change: "Cambia cartella",
  open: "Apri BOARD.md",
  add: "Nuovo widget",
  remove: "Rimuovi questo widget",
  removeNote: "La cartella e i suoi file restano dove sono.",
  color: "Colore della cartella",
  noFolderTitle: "Scegli una cartella di lavoro",
  noFolder: "Il widget mostra ciò che è scritto nel suo BOARD.md: attività, scadenze, cosa spetta a te.",
  choose: "Scegli cartella",
  noBoardTitle: "Questa cartella non ha ancora una board",
  noBoard: "Crea qui un BOARD.md vuoto. Potete compilarlo tu o il tuo agente.",
  create: "Crea BOARD.md",
  empty: "La board è vuota. Aggiungi un'attività in BOARD.md o chiedi al tuo agente di farlo.",
  allDone: "Qui è tutto fatto.",
  done: (n) => (n === 1 ? "1 completata" : `${n} completate`),
  blocked: "Bloccata",
  dueToday: "oggi",
  dueIn: (d) => (d === 1 ? "domani" : `tra ${d} giorni`),
  late: (d) => (d === 1 ? "in ritardo di 1 giorno" : `in ritardo di ${d} giorni`),
  projectDue: (d) => (d === 0 ? "Scade oggi" : d === 1 ? "Manca 1 giorno" : `Mancano ${d} giorni`),
  projectLate: (d) => (d === 1 ? "Scaduto da 1 giorno" : `Scaduto da ${d} giorni`),
  onTrack: "In linea con i tempi",
  ahead: (n) => (n === 1 ? "1 punto in anticipo" : `${n} punti in anticipo`),
  behind: (n) => (n === 1 ? "1 punto in ritardo" : `${n} punti in ritardo`),
  barLabel: (w, t) => `Lavoro fatto ${w}%` + (t === null ? "" : `, tempo usato ${t}%`),
  stale: "La board è cambiata nel frattempo. Questa è la versione attuale.",
  close: "Chiudi",
  settingsFolder: "Cartella:",
  noCommand: "Il comando folderboard manca o non è aggiornato. Installa la versione attuale e il widget parte da solo.",
}

/**
 * Interface text for a language tag; English when not translated.
 * @param {string} language
 */
export function textFor(language) {
  return language.toLowerCase().startsWith("it") ? it : en
}
