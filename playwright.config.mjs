import { defineConfig } from "@playwright/test";
export default defineConfig({
  testDir: "./tests",
  testMatch: "*.spec.mjs",
  workers: 1,
  use: {
    baseURL: "http://127.0.0.1:8361",
    launchOptions: { executablePath: process.env.CHROMIUM_PATH || undefined },
  },
  webServer: {
    command: "python -m http.server 8361 --directory site --bind 127.0.0.1",
    url: "http://127.0.0.1:8361",
    reuseExistingServer: false,
    stderr: "ignore",
  },
});
