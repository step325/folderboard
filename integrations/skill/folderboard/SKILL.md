---
name: folderboard
description: Keep the project's BOARD.md current (tasks, progress, deadlines, what the user must do, what to ask the client). Use when a folder contains BOARD.md and you finish, start or block a task, discover something only the user or the client can provide, or a date changes; and when the user asks for project status or to set up a board.
---

The user watches `BOARD.md` in a desktop widget. Change it with the `folderboard` command, one line at a time; do not read or rewrite the whole file.

```
folderboard show                          open items, progress, deadline
folderboard set "<item>" 60%              also: todo, doing, blocked
folderboard done "<item>"
folderboard add task "<text>" @2027-01-10   sections: task, me, client; date optional
folderboard due "<item>" 2027-01-15         or: none
folderboard recap "<one sentence: where we are, what is next>"
folderboard rm "<item>"
folderboard prune                         collapse finished items to a count
folderboard init "<title>"                only when the user wants a board
```

`<item>` is any part of the item text that matches one item only.

When to write:
- A task starts, moves by a visible step, finishes or gets blocked. Put the reason in the text: `Domain: waiting for DNS`.
- Only the user can do it (pay, sign, decide, log in): `add me`.
- Only the client can answer or provide it: `add client`.
- At the end of a piece of work, update `recap`.

Rules:
- Percentages reflect verified work. Mark `done` only after checking the result.
- Never invent deadlines, and never change the dates in the header unless the user asks.
- Items under Me and Client are closed by the user, or when you have proof they are done.
- One short line per item, in the user's language. No secrets.
- More than about ten finished items: `prune`.

Without the command, edit the single line in `BOARD.md`: `- [ ]` to do, `- [/] text 60%` in progress, `- [x]` done, `- [!]` blocked, with an optional `@YYYY-MM-DD` at the end.
