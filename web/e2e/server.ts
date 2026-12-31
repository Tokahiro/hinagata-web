import { type ChildProcessByStdio, spawn } from "node:child_process";
import { once } from "node:events";
import { mkdtemp, rm } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { createInterface } from "node:readline";
import type { Readable } from "node:stream";

import { expect, test as base } from "@playwright/test";

export { expect };

/** Starts a server with an empty database for each test. */
export const test = base.extend<{ baseURL: string }>({
  // Playwright requires an object pattern here.
  // eslint-disable-next-line no-empty-pattern
  baseURL: async ({}, use, testInfo) => {
    const program = process.env.SERVER;
    if (!program) throw new Error("SERVER is not set. Run: cargo xtask e2e");
    const data = await mkdtemp(join(tmpdir(), "expenses-e2e-"));
    const server = spawn(program, {
      env: { DATA_DIR: data, PORT: "0", WEB_DIR: join(import.meta.dirname, "../app/dist") },
      stdio: ["ignore", "pipe", "pipe"],
    });
    let log = "";
    server.stderr.on("data", (part) => (log += part));
    try {
      await use(await urlOf(server));
    } finally {
      if (server.exitCode === null && server.kill("SIGTERM")) await once(server, "exit");
      await rm(data, { recursive: true });
      if (testInfo.status !== testInfo.expectedStatus) console.error(log);
    }
  },
});

async function urlOf(server: ChildProcessByStdio<null, Readable, Readable>): Promise<string> {
  for await (const line of createInterface({ input: server.stdout })) {
    const url = line.match(/^listening on (http:.+)$/)?.[1];
    if (url) return url;
  }
  throw new Error("the server exited before it was ready");
}
