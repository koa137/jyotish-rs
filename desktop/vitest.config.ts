import { defineConfig } from "vitest/config";
import solid from "vite-plugin-solid";

export default defineConfig({
  // Disable the solid-refresh HMR runtime under vitest: its `/@solid-refresh`
  // import fails Windows URL parsing and breaks .tsx test suites.
  plugins: [solid({ hot: false })],
  test: { environment: "node", include: ["src/**/*.test.ts"] },
});
