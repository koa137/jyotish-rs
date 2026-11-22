import { defineConfig } from "vitest/config";
import solid from "@solidjs/vite-plugin";

export default defineConfig({
  plugins: [solid()],
  test: {
    environment: "node",
    include: ["src/**/*.test.ts"],
    // Worker threads, not forked processes: under Bun on Windows the forks
    // pool fails to start ("child.channel?.unref is not a function").
    pool: "threads",
  },
});
