import type { Failure } from "../effects.ts";

/** The confirmation dialog for removing an expense. */
export type RemovalView = {
  readonly id: string;
  readonly what: string;
  readonly amount: string;
  readonly problem: string | null;
  /** While true, the dialog cannot be closed. */
  readonly removing: boolean;
};

export function removalProblem(failure: Failure): string {
  switch (failure.kind) {
    case "unreachable":
      return "The server did not respond. Try again.";
    case "invalid":
      return failure.message;
    default:
      return "The server has a problem. Try again later.";
  }
}
