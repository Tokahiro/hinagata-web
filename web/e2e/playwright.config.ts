import { defineConfig, devices } from "@playwright/test";

const executablePath = process.env.CHROMIUM_PATH;

export default defineConfig({
  testDir: ".",
  outputDir: "../test-results",
  forbidOnly: true,
  reporter: "list",
  use: {
    // If it is not set, Playwright uses its own browser.
    launchOptions: executablePath ? { executablePath } : {},
  },
  projects: [
    { name: "phone", use: { ...devices["Pixel 7"], viewport: { width: 360, height: 740 } } },
    {
      name: "desktop",
      // One screen size is enough for this test.
      testIgnore: "proxy.spec.ts",
      use: { viewport: { width: 1280, height: 800 } },
    },
  ],
});
