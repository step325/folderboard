import { defineConfig } from "vitest/config"

export default defineConfig({
  root: "ui",
  base: "./",
  clearScreen: false,
  server: { port: 5183, strictPort: true },
  build: { outDir: "../dist", emptyOutDir: true, target: ["es2022", "chrome110", "safari16"], assetsInlineLimit: 0 },
  test: { environment: "happy-dom" },
})
