import { expect, test } from "bun:test";

import { parseCents, showCents } from "../src/money.ts";
import { textError } from "../src/text.ts";
import { showDay, showTime } from "../src/time.ts";

test("amounts are parsed with a point or a comma", () => {
  const amounts = ["12", "12.5", "12,50", " 12.50 ", "0,01", "007"];
  expect(amounts.map(parseCents)).toEqual([1200, 1250, 1250, 1250, 1, 700]);
  const others = ["", "-1", "+1", "1.000", "1,000.00", "12.", ".5", "1e3", "12 50", "EUR 5"];
  expect(others.filter((text) => parseCents(text) !== null)).toEqual([]);
});

test("amounts are formatted with two decimals", () => {
  expect(showCents(1250, "EUR")).toBe("12.50 EUR");
  expect(showCents(-5, "CHF")).toBe("-0.05 CHF");
  expect(showCents(100_000_000, "EUR")).toBe("1000000.00 EUR");
});

test("the length of a text is in characters, not UTF-16 units", () => {
  expect(textError("\u{1f35d}".repeat(40), 40, "missing")).toBeNull();
  expect(textError("x".repeat(41), 40, "missing")).toBe("Use at most 40 characters. You have 41.");
  expect(textError("", 40, "missing")).toBe("missing");
  expect(textError("a\tb", 40, "missing")).toContain("control characters");
});

test("a time shows the day if it is not today", () => {
  const at = Date.UTC(2026, 11, 24, 9, 5);
  expect(showDay(at)).toBe("24 Dec 2026");
  expect(showTime(at, Date.UTC(2026, 11, 24, 23, 59))).toBe("09:05");
  expect(showTime(at, Date.UTC(2026, 11, 25))).toBe("24 Dec 2026, 09:05");
});
