# Folderboard

Desktop widgets that show where each of your work folders stands: recap, progress, deadlines, what is up to you, and what to ask the client. For Linux and Windows.

![Two widgets, one ahead of schedule and one behind](docs/widgets.png)

Each widget is linked to one folder and reads one file in it, `BOARD.md`. You can edit that file by hand; your coding agent can keep it current for you.

On the progress bar, the fill is work done and the notch is time used. If the notch is ahead of the fill, you are behind schedule.

## The file

```markdown
# Harbour Café website
> Menu and booking page are online. Next: connect payments.
2026-12-10 -> 2027-01-20

## Task
- [/] Card payments 60% @2027-01-10
- [ ] Opening hours on the map listing
- [!] Domain transfer: waiting for DNS
- [x] Menu page
done: 4

## Me
- [ ] Approve the home page photo @2026-12-31

## Client
- [ ] Ask for photos of the new dishes
```

| Write | Meaning |
|---|---|
| `>` line | One-sentence recap |
| `start -> due` | Project dates; `-> due` alone also works |
| `[ ]` `[/]` `[x]` `[!]` | To do, in progress, done, blocked |
| `60%` | Progress of an item marked `[/]` |
| `@2027-01-10` | Item deadline, at the end of the line |
| `done: 4` | Finished items collapsed into a count |

Totals, days left and delays are calculated by the widget and never written to the file, so they cannot go stale. Only `Task` items count towards progress. Italian headings (`Lavori`, `Io`, `Cliente`) work too.

## Install

Download the file for your system from the [latest release](https://github.com/step325/folderboard/releases/latest):

| System | File | Contents |
|---|---|---|
| Windows 10 and 11 | `…-setup.exe` | The widgets |
| Windows 10 and 11 | `…-command-windows-x64.zip` | The `folderboard` command: put it in a folder on your `PATH` |
| Debian 12, Ubuntu 22.04 or later | `.deb` | The widgets and the command |
| Fedora | `.rpm` | The widgets and the command |
| Other Linux | `…-linux-x64.tar.gz` | The same two programs; they need WebKitGTK 4.1 and `libayatana-appindicator` |
| KDE Plasma 6 | `.plasmoid` | The [Plasma widget](#kde-plasma) |

The programs are not signed, so Windows may warn you the first time: choose *More info*, then *Run anyway*. `SHA256SUMS` lets you check the downloads.

Start `folderboard-app` and pick a folder. The menu on each widget adds more widgets, changes the folder or the colour. Drag a widget by its tab, resize it from the bottom right corner. The tray icon has *Start at login*, which is off by default.

### KDE Plasma

There is also a native Plasma 6 widget, which you add from *Add or Manage Widgets* like any other. It needs the `folderboard` command.

```sh
kpackagetool6 -t Plasma/Applet -i folderboard-*.plasmoid    # use -u to update
```

## Use it with your agent

The `folderboard` command changes one line at a time, so an agent never has to load or rewrite the whole file:

```sh
folderboard init "Harbour Café website"
folderboard add client "Ask for photos of the new dishes" @2027-01-10
folderboard set payments 60%
folderboard done "menu page"
folderboard show
```

Writes are locked and atomic: several agents can work on the same board at once.

`folderboard install` lists what it would change to connect your agents, and `folderboard install --yes` does it. `folderboard uninstall --yes` reverses it.

| Agent | Skill | Board summary at start | Reminder at the end |
|---|---|---|---|
| Claude Code | yes | yes | yes |
| Codex | yes | yes, after you approve the hooks with `/hooks` | yes |
| OpenCode 2 | yes | yes | yes |
| Others that read `~/.agents/skills` | copy it from [`integrations/skill`](integrations/skill/folderboard/SKILL.md) | no | no |

The reminder appears only if project files changed and the board did not, at most once every 30 minutes. Folders without a `BOARD.md` are left alone.

For agents without skills, add this to `AGENTS.md`:

```markdown
Project status lives in BOARD.md. Update it with `folderboard set|done|add|recap` when a task moves,
and put what only the user or the client can do under `me` or `client`. Run `folderboard --help` first.
```

## Limits

- On Wayland the widgets run through XWayland, because Wayland does not let apps stay below other windows.
- macOS is not supported.
- On Windows, the widgets use WebView2, which may contact Microsoft on its own. Folderboard itself sends nothing.
- `folderboard` looks for `BOARD.md` in parent folders too, and skips boards owned by other users. Windows does not get that owner check: outside your home folder, only the folders up to the one with `.git` are searched.

The board summary is passed to your agent as text. As with `AGENTS.md`, check it before working in a repository you do not trust.

## Build

You need Rust 1.94, Node 22 or later and the [Tauri prerequisites](https://v2.tauri.app/start/prerequisites/).

```sh
npm ci
cargo install --path crates/cli   # the folderboard command
npx tauri build                   # the widgets, in target/release
```

Tests: `./tests/run_all_tests.sh`

| Folder | Contents |
|---|---|
| `crates/core` | Format, calculations, safe writes |
| `crates/cli` | The `folderboard` command, hooks, installer |
| `app`, `ui` | The widgets (Tauri, TypeScript) |
| `plasmoid` | The Plasma widget (QML), and the texts and rules it shares with `ui` |
| `integrations` | Skill and OpenCode plugin |

## License

MIT
