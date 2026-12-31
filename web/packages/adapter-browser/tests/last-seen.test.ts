import { afterEach, beforeEach, expect, mock, spyOn, test } from "bun:test";

import { keepLastSeen, readLastSeen } from "@app/adapter-browser";

const SEEN = {
  household: { currency: "EUR", people: [], expenses: [], balances: [], settlement: [] },
  seenAt: 1,
};

let kept: string | null = null;
const storage = {
  getItem: () => kept,
  setItem: (_: string, text: string) => {
    kept = text;
  },
};

beforeEach(() => {
  kept = null;
  Object.assign(globalThis, { localStorage: storage });
});
afterEach(() => {
  mock.restore();
  Reflect.deleteProperty(globalThis, "localStorage");
});

test("stored data is read back, and invalid data is ignored", () => {
  expect(readLastSeen()).toBeNull();
  keepLastSeen(SEEN);
  expect(readLastSeen()).toEqual(SEEN);

  const others = ["{", "1", "{}", '{"seenAt":1}', JSON.stringify({ ...SEEN, seenAt: "1" })];
  for (const other of others) {
    kept = other;
    expect(readLastSeen()).toBeNull();
  }
});

test("a full storage does not throw", () => {
  const warn = spyOn(console, "warn").mockImplementation(() => {});
  spyOn(storage, "setItem").mockImplementation(() => {
    throw new Error("full");
  });
  keepLastSeen(SEEN);
  expect(warn).toHaveBeenCalledTimes(1);
});
