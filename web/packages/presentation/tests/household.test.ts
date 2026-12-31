import { expect, test } from "bun:test";

import { isHousehold } from "@app/presentation";

import { DINNER, HOME } from "./driver.ts";

test("a value with a missing or invalid field is not a household", () => {
  expect(isHousehold(HOME)).toBe(true);
  const others = [
    null,
    "home",
    {},
    { ...HOME, currency: 1 },
    { ...HOME, people: [{ id: "p1" }] },
    { ...HOME, expenses: [{ ...DINNER, sharedBy: "p1" }] },
    { ...HOME, expenses: [{ ...DINNER, cents: 12.5 }] },
    { ...HOME, balances: [null] },
    { ...HOME, settlement: undefined },
  ];
  for (const other of others) expect(isHousehold(other)).toBe(false);
});
