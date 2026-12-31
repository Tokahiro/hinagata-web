import { afterEach, expect, mock, spyOn, test } from "bun:test";

import { addExpense, addPerson, loadHousehold, removeExpense } from "@app/adapter-api";

const HOME = { currency: "EUR", people: [], expenses: [], balances: [], settlement: [] };
const DINNER = { id: "e/1", what: "Dinner", cents: 1250, paidBy: "p1", sharedBy: ["p1"] };

afterEach(() => mock.restore());

function answers(status: number, body?: unknown) {
  const text = status === 204 ? null : body ? JSON.stringify(body) : "<h1>Log in</h1>";
  const response = new Response(text, { status });
  return spyOn(globalThis, "fetch").mockResolvedValue(response);
}

test("each call sends its request and returns the response", async () => {
  const fetch = answers(200, HOME);
  const sent = () => {
    const [address, init] = fetch.mock.lastCall ?? [];
    return [init?.method, address, init?.body && JSON.parse(String(init.body))];
  };
  expect(await loadHousehold()).toEqual({ ok: true, value: HOME });
  expect(sent()).toEqual(["GET", "/api/household", undefined]);

  answers(201, { id: "p1", name: "Anna" });
  expect(await addPerson({ id: "p1", name: "Anna" })).toEqual({ ok: true, value: null });
  expect(sent()).toEqual(["POST", "/api/people", { id: "p1", name: "Anna" }]);

  answers(200, DINNER);
  expect(await addExpense(DINNER)).toEqual({ ok: true, value: null });
  const { id: _, ...content } = DINNER;
  expect(sent()).toEqual(["PUT", "/api/expenses/e%2F1", content]);

  answers(204);
  expect(await removeExpense("e1")).toEqual({ ok: true, value: null });
  expect(sent()).toEqual(["DELETE", "/api/expenses/e1", undefined]);
});

test("a response that is not from the server is an error", async () => {
  const broken = { ok: false, failure: { kind: "broken" } } as const;
  // The login page of a proxy can have status 200. It must not count as saved.
  const calls = {
    loadHousehold,
    addPerson: () => addPerson({ id: "p1", name: "Anna" }),
    addExpense: () => addExpense(DINNER),
    removeExpense: () => removeExpense("e1"),
  };
  for (const [name, call] of Object.entries(calls)) {
    answers(200);
    expect([name, await call()]).toEqual([name, broken]);
  }
  answers(200, { ...HOME, people: null });
  expect(await loadHousehold()).toEqual(broken);
  answers(502);
  expect(await loadHousehold()).toEqual(broken);
});

test("each error code maps to a failure, and a network error is unreachable", async () => {
  const kinds = {
    personNotFound: "not-found",
    expenseNotFound: "not-found",
    nameTaken: "name-taken",
    conflict: "conflict",
    tooSlow: "unreachable",
    otherOrigin: "broken",
    broken: "broken",
  } as const;
  for (const [code, kind] of Object.entries(kinds)) {
    answers(400, { code });
    expect(await removeExpense("e1")).toEqual({ ok: false, failure: { kind } });
  }
  answers(422, { code: "invalid", detail: "a name must be short" });
  const refused = { kind: "invalid", message: "A name must be short." } as const;
  expect(await addPerson({ id: "p1", name: "Anna" })).toEqual({ ok: false, failure: refused });

  spyOn(globalThis, "fetch").mockRejectedValue(new TypeError("no network"));
  expect(await removeExpense("e1")).toEqual({ ok: false, failure: { kind: "unreachable" } });
});
