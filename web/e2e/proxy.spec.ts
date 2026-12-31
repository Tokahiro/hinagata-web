import { once } from "node:events";
import { createServer, request, type Server } from "node:http";
import type { AddressInfo } from "node:net";

import { expect, test } from "./server.ts";

type Mode = "forward" | "login" | "bad-gateway" | "no-response";

test("a proxy can show its login page, and the app opens when the server is down", async ({
  page,
  baseURL,
}) => {
  let mode: Mode = "forward";
  const proxy = createServer((incoming, outgoing) => {
    if (mode === "forward") {
      const { method, headers, url } = incoming;
      const forwarded = request(new URL(url ?? "/", baseURL), { method, headers }, (response) => {
        outgoing.writeHead(response.statusCode ?? 500, response.headers);
        response.pipe(outgoing);
      });
      incoming.pipe(forwarded);
    } else if (mode === "bad-gateway") {
      outgoing.writeHead(502).end("Bad gateway");
    } else if (mode === "no-response") {
      // Keep the request open.
    } else if (incoming.url === "/login") {
      outgoing.writeHead(200, { "content-type": "text/html" }).end("<h1>Log in</h1>");
    } else {
      outgoing.writeHead(302, { location: "/login" }).end();
    }
  });
  const url = await listen(proxy);
  try {
    await page.goto(url);
    await page.getByLabel("Name").fill("Anna");
    await page.getByRole("button", { name: "Add person" }).click();
    await expect(page.getByText("Added: Anna")).toBeVisible();
    await page.evaluate(() => navigator.serviceWorker.ready);

    const people = page.getByRole("region", { name: "People" });
    mode = "bad-gateway";
    await page.reload();
    await expect(page.getByText(/You see the data from \d\d:\d\d\./)).toBeVisible();
    await expect(people).toContainText("Anna");

    mode = "forward";
    await page.getByRole("button", { name: "Try again" }).press("Enter");
    await expect(page.getByRole("heading", { name: "Expenses", exact: true })).toBeFocused();

    mode = "no-response";
    await page.reload({ timeout: 10_000 });
    await expect(people).toContainText("Anna");

    mode = "login";
    // The browser delays a second request to the same URL while the first one is open.
    proxy.closeAllConnections();
    await page.reload();
    await expect(page.getByRole("heading", { name: "Log in" })).toBeVisible();
  } finally {
    proxy.closeAllConnections();
    proxy.close();
  }
});

async function listen(server: Server): Promise<string> {
  server.listen(0, "127.0.0.1");
  await once(server, "listening");
  return `http://127.0.0.1:${(server.address() as AddressInfo).port}/`;
}
