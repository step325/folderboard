import { execFile } from "node:child_process"
import { Plugin } from "@opencode/plugin"

const BIN = "folderboard" // replaced by install

/** Runs a Folderboard hook. Any problem means an empty answer: the agent goes on as usual. */
function hook(event: "start" | "stop", session: string, cwd: string): Promise<string> {
  return new Promise((resolve) => {
    const child = execFile(BIN, ["hook", event], { timeout: 10_000 }, (error, stdout) => resolve(error ? "" : stdout.trim()))
    child.stdin?.on("error", () => {})
    child.stdin?.end(JSON.stringify({ session_id: session, cwd }))
  })
}

function reasonOf(output: string): string {
  try {
    return JSON.parse(output).reason ?? ""
  } catch {
    return ""
  }
}

export default Plugin.define({
  id: "folderboard",
  async setup(ctx) {
    const started = new Set<string>()
    const cwd = ctx.location.directory

    await ctx.session.hook("experimental.step", async (event) => {
      if (started.has(event.sessionID)) return
      started.add(event.sessionID)
      const text = await hook("start", event.sessionID, cwd)
      if (text) event.messages.push({ text })
    })

    await ctx.session.hook("experimental.idle", async (event) => {
      const text = reasonOf(await hook("stop", event.sessionID, cwd))
      if (text) await ctx.session.synthetic({ sessionID: event.sessionID, text })
    })
  },
})
