// A scripted model for testing agent hooks offline: first writes a file, then says "done".
// Serves the OpenAI Responses and Chat Completions streaming formats and logs every request.
import { appendFileSync } from "node:fs"
import { createServer } from "node:http"

const [port, log, tool, args] = process.argv.slice(2)

const send = (res, events, named) => {
  res.writeHead(200, { "content-type": "text/event-stream" })
  for (const e of events) res.write(`${named ? `event: ${e.type}\n` : ""}data: ${typeof e === "string" ? e : JSON.stringify(e)}\n\n`)
  res.end()
}

function responses(useTool) {
  const item = useTool
    ? { type: "function_call", id: "fc_1", call_id: "call_1", name: tool, arguments: args }
    : { type: "message", id: "msg_1", role: "assistant", content: [{ type: "output_text", text: "done" }] }
  const usage = { input_tokens: 1, output_tokens: 1, total_tokens: 2 }
  return [
    { type: "response.created", response: { id: "r" } },
    { type: "response.output_item.done", output_index: 0, item },
    { type: "response.completed", response: { id: "r", usage } },
  ]
}

function chat(useTool) {
  const call = { index: 0, id: "call_1", type: "function", function: { name: tool, arguments: args } }
  const chunk = (delta, finish_reason = null) => ({ id: "c", object: "chat.completion.chunk", created: 1, model: "fake", choices: [{ index: 0, delta, finish_reason }] })
  const delta = useTool ? { role: "assistant", tool_calls: [call] } : { role: "assistant", content: "done" }
  return [chunk(delta), chunk({}, useTool ? "tool_calls" : "stop"), "[DONE]"]
}

createServer(async (req, res) => {
  let body = ""
  for await (const part of req) body += part
  if (req.method !== "POST") return res.writeHead(404).end()
  appendFileSync(log, `${body}\n`)
  const hasTool = body.includes(`"${tool}"`)
  const useTool = hasTool && !body.includes("call_1")
  if (req.url.endsWith("/responses")) send(res, responses(useTool), true)
  else send(res, chat(useTool), false)
}).listen(Number(port), "127.0.0.1")
