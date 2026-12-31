import type { Answer, Effect } from "./effects.ts";
import type { Household } from "./household.ts";
import { showTime } from "./time.ts";

export type LastSeen = {
  readonly household: Household;
  /** Milliseconds since 1970. */
  readonly seenAt: number;
};

/** The household and its loading state. */
export type Data = {
  /**
   * What the browser says. It never stops a request, because a server on the same machine still
   * responds without a network.
   */
  readonly online: boolean;
  readonly loading: boolean;
  /** Something changed during the current load, so another one must follow. */
  readonly again: boolean;
  readonly failure: "unreachable" | "broken" | null;
  readonly lastSeen: LastSeen | null;
};

export const NO_DATA: Data = {
  online: true,
  loading: false,
  again: false,
  failure: null,
  lastSeen: null,
};

/** Runs one load at a time, so that an old answer cannot replace a newer one. */
export function load(data: Data): [Data, Effect[]] {
  if (data.loading) return [{ ...data, again: true }, []];
  return [{ ...data, loading: true, again: false }, [{ kind: "load" }]];
}

export function loaded(data: Data, answer: Answer<Household>, now: number): [Data, Effect[]] {
  const idle = { ...data, loading: false };
  const effects: Effect[] = [];
  let next: Data;
  if (answer.ok) {
    const lastSeen = { household: answer.value, seenAt: now };
    next = { ...idle, failure: null, lastSeen };
    effects.push({ kind: "keep", lastSeen });
  } else {
    const failure = answer.failure.kind === "unreachable" ? "unreachable" : "broken";
    next = { ...idle, failure };
  }
  if (!data.again) return [next, effects];
  const [reloading, more] = load({ ...next, again: false });
  return [reloading, [...effects, ...more]];
}

/** Why the data may be out of date, or null. */
export function noticeText(data: Data, now: number): string | null {
  const age = data.lastSeen
    ? `You see the data from ${showTime(data.lastSeen.seenAt, now)}.`
    : "There is no data on this device yet.";
  if (data.failure === "unreachable") {
    return data.online ? `The server does not respond. ${age}` : `You are offline. ${age}`;
  }
  if (data.failure === "broken") return `The server has a problem. ${age}`;
  return null;
}
