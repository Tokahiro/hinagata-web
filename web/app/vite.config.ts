import solid from "@solidjs/vite-plugin";
import { defineConfig } from "vite";
import { VitePWA } from "vite-plugin-pwa";

export default defineConfig({
  // The Content-Security-Policy blocks data: URLs.
  build: { assetsInlineLimit: 0 },
  // For `bun run dev`: `cargo run -p server` must run at the same time.
  server: { proxy: { "/api": "http://127.0.0.1:3000" } },
  plugins: [
    solid(),
    VitePWA({
      // Updates at the next start. An immediate reload would lose what the user has typed.
      registerType: "autoUpdate",
      injectRegister: "script-defer",
      manifest: {
        id: "/",
        name: "Expenses",
        short_name: "Expenses",
        description: "Who paid what, and who owes whom.",
        display: "standalone",
        background_color: "#ffffff",
        theme_color: "#ffffff",
        icons: [
          { src: "/icon.svg", sizes: "any", type: "image/svg+xml" },
          { src: "/icon.png", sizes: "512x512", type: "image/png", purpose: "any maskable" },
        ],
      },
      workbox: {
        // The app has only one page, "/". Other URLs must get the 404 of the server.
        navigateFallback: null,
        cleanupOutdatedCaches: true,
        // Load "/" from the network first, so that a proxy can show its login page (SECURITY.md).
        // Use the precached page if the server does not respond.
        directoryIndex: null,
        runtimeCaching: [
          {
            urlPattern: ({ request, url }) => request.mode === "navigate" && url.pathname === "/",
            handler: "NetworkFirst",
            options: {
              networkTimeoutSeconds: 3,
              plugins: [
                {
                  // Never cache the response, which can be the login page. Fall back to the
                  // precached index.html, which matches the precached assets.
                  cacheWillUpdate: async () => null,
                  cachedResponseWillBeUsed: () =>
                    caches.match("/index.html", { ignoreSearch: true }),
                  fetchDidSucceed: async ({ response }) => {
                    if (response.status >= 500) throw new Error("the server is not available");
                    return response;
                  },
                },
              ],
            },
          },
        ],
      },
    }),
  ],
});
