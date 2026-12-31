import type { Failure } from "@app/presentation";

import type { Problem } from "./generated/index.ts";

/** Maps the body of an error response. It can also come from a proxy and contain anything. */
export function failureOf(body: unknown): Failure {
  const problem = body as Partial<Problem> | null;
  switch (problem?.code) {
    case "invalid":
      return { kind: "invalid", message: sentence(String(problem.detail)) };
    case "personNotFound":
    case "expenseNotFound":
      return { kind: "not-found" };
    case "nameTaken":
      return { kind: "name-taken" };
    case "conflict":
      return { kind: "conflict" };
    // The server timed out, but the write can still succeed.
    case "tooSlow":
      return { kind: "unreachable" };
    default:
      return { kind: "broken" };
  }
}

/** The messages of the server start in lower case and have no full stop. */
function sentence(text: string): string {
  return `${text.charAt(0).toUpperCase()}${text.slice(1)}.`;
}
