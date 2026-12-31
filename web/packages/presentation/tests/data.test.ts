import { expect, test } from "bun:test";

import { Screen } from "@app/presentation";

import { failed, HOME, NOON, ready, send } from "./driver.ts";

const LAST_SEEN = { household: HOME, seenAt: Date.UTC(2026, 11, 25, 8, 5) };
const LOADED = { kind: "loaded", answer: { ok: true, value: HOME } } as const;

test("the first start loads, shows and stores the household", () => {
  const screen = new Screen();
  expect(send(screen, { kind: "opened", online: true, lastSeen: null })).toEqual([
    { kind: "load" },
  ]);
  expect(screen.view()).toMatchObject({ loading: true, household: null, notice: null });

  expect(send(screen, LOADED)).toEqual([
    { kind: "keep", lastSeen: { household: HOME, seenAt: NOON } },
  ]);
  expect(screen.view()).toMatchObject({ loading: false, notice: null });
  expect(screen.view().household).toEqual({
    people: [
      { id: "p1", name: "Anna", standing: "gets-back", balance: "gets back 6.25 EUR" },
      { id: "p2", name: "Bo", standing: "owes", balance: "owes 6.25 EUR" },
    ],
    payments: [{ id: "p2 p1", from: "Bo", to: "Anna", amount: "6.25 EUR" }],
    expenses: [
      {
        id: "e1",
        what: "Dinner",
        amount: "12.50 EUR",
        paidBy: "Anna",
        sharedBy: "everyone",
        day: "25 Dec 2026",
      },
    ],
  });
});

test("an expense lists its sharers unless everyone shares it", () => {
  const people = [...HOME.people, { id: "p3", name: "Cy" }];
  const { household } = ready({ ...HOME, people }).view();
  expect(household?.expenses[0]?.sharedBy).toBe("Anna, Bo");
  expect(household?.people[2]).toMatchObject({ standing: "even", balance: "is even" });
});

test("an offline start shows the stored data with its time, or a notice", () => {
  const unreachable = { kind: "loaded", answer: failed("unreachable") } as const;
  const empty = new Screen();
  send(empty, { kind: "opened", online: false, lastSeen: null }, unreachable);
  expect(empty.view().household).toBeNull();
  expect(empty.view().notice).toBe("You are offline. There is no data on this device yet.");

  const screen = new Screen();
  // A server on the same machine can still respond.
  expect(send(screen, { kind: "opened", online: false, lastSeen: LAST_SEEN })).toEqual([
    { kind: "load" },
  ]);
  expect(screen.view().household?.people).toHaveLength(2);
  expect(screen.view().notice).toBeNull();
  send(screen, unreachable);
  expect(screen.view().notice).toBe("You are offline. You see the data from 08:05.");

  expect(send(screen, { kind: "online-changed", online: true })).toEqual([{ kind: "load" }]);
  expect(screen.view().notice).toBeNull();
  send(screen, LOADED);
  expect(screen.view().notice).toBeNull();
});

test("a failed load keeps the data and can be retried", () => {
  const screen = ready();
  send(screen, { kind: "refresh" }, { kind: "loaded", answer: failed("unreachable") });
  expect(screen.view().household?.expenses).toHaveLength(1);
  expect(screen.view().notice).toBe("The server does not respond. You see the data from 12:40.");
  expect(send(screen, { kind: "refresh" })).toEqual([{ kind: "load" }]);
  send(screen, { kind: "loaded", answer: failed("broken") });
  expect(screen.view().notice).toStartWith("The server has a problem.");
});

test("a refresh during a load runs after it", () => {
  const screen = ready();
  expect(send(screen, { kind: "refresh" })).toEqual([{ kind: "load" }]);
  expect(send(screen, { kind: "refresh" })).toEqual([]);
  expect(send(screen, { kind: "refresh" })).toEqual([]);
  expect(send(screen, LOADED).map(({ kind }) => kind)).toEqual(["keep", "load"]);
  expect(send(screen, LOADED).map(({ kind }) => kind)).toEqual(["keep"]);
  expect(screen.view().loading).toBe(false);
});
