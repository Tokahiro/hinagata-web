import { describe, expect, test } from "bun:test";

import type { Answer, Input, Screen } from "@app/presentation";

import { ANNA, BO, DINNER, DONE, failed, HOME, ready, send } from "./driver.ts";

const submitted = (newId: string): Input => ({ kind: "expense-submitted", newId });
const removed = (answer: Answer): Input => ({ kind: "removal-answered", answer });
const answered = (answer: Answer): Input => ({ kind: "expense-answered", answer });

function fill(screen: Screen): void {
  send(
    screen,
    { kind: "what-typed", text: " Bread " },
    { kind: "amount-typed", text: "3,20" },
    { kind: "payer-picked", id: BO.id },
  );
}

const BREAD = {
  id: "n1",
  what: "Bread",
  cents: 320,
  paidBy: BO.id,
  sharedBy: [ANNA.id, BO.id],
};

describe("adding", () => {
  test("everyone shares by default, and the form is empty after saving", () => {
    const screen = ready();
    fill(screen);
    expect(send(screen, submitted("n1"))).toEqual([{ kind: "add-expense", expense: BREAD }]);
    expect(screen.view().expenseForm?.saving).toBe(true);
    expect(send(screen, submitted("n2"))).toEqual([]);

    expect(send(screen, answered(DONE))).toEqual([{ kind: "load" }]);
    expect(screen.view().message).toBe("Added: Bread");
    expect(screen.view().expenseForm).toEqual(ready().view().expenseForm);
  });

  test("a sharer can be deselected and selected again", () => {
    const screen = ready();
    const toggle = { kind: "sharer-toggled", id: ANNA.id } as const;
    fill(screen);
    send(screen, toggle);
    expect(screen.view().expenseForm?.sharers).toEqual([
      { ...ANNA, shares: false },
      { ...BO, shares: true },
    ]);
    send(screen, toggle);
    expect(screen.view().expenseForm?.sharers[0]?.shares).toBe(true);
    send(screen, toggle);
    expect(send(screen, submitted("n1"))).toEqual([
      { kind: "add-expense", expense: { ...BREAD, sharedBy: [BO.id] } },
    ]);
  });

  test("each invalid field has an error, and the first one gets the focus", () => {
    const screen = ready();
    send(screen, { kind: "sharer-toggled", id: ANNA.id }, { kind: "sharer-toggled", id: BO.id });
    expect(send(screen, submitted("n1"))).toEqual([{ kind: "focus", field: "what" }]);
    expect(screen.view().expenseForm).toMatchObject({
      whatError: "Say what it was for.",
      amountError: "Type an amount such as 12.50.",
      payerError: "Choose who paid.",
      sharersError: "Choose at least one person.",
      saving: false,
    });
    fill(screen);
    send(screen, { kind: "sharer-toggled", id: BO.id });
    expect(screen.view().expenseForm).toMatchObject({
      whatError: null,
      amountError: null,
      payerError: null,
      sharersError: null,
    });
  });

  test("amounts from 0.01 to 1000000 are valid", () => {
    for (const [text, right] of [
      ["0", false],
      ["0.01", true],
      ["1000000", true],
      ["1000000.01", false],
      ["9".repeat(400), false],
    ] as const) {
      const screen = ready();
      fill(screen);
      send(screen, { kind: "amount-typed", text }, submitted("n1"));
      expect([text, screen.view().expenseForm?.saving]).toEqual([text, right]);
    }
  });

  test("there is no expense form without people", () => {
    const empty = { ...HOME, people: [], expenses: [], balances: [], settlement: [] };
    expect(ready(empty).view().expenseForm).toBeNull();
  });
});

describe("lost answers", () => {
  test("a retry after a lost answer has the same id, and a new one after a conflict", () => {
    const screen = ready();
    fill(screen);
    send(screen, submitted("n1"));
    expect(send(screen, answered(failed("unreachable")))).toEqual([{ kind: "load" }]);
    expect(screen.view().expenseForm).toMatchObject({ what: " Bread ", saving: false });
    expect(send(screen, submitted("n2"))).toEqual([{ kind: "add-expense", expense: BREAD }]);

    send(
      screen,
      answered(failed("unreachable")),
      { kind: "amount-typed", text: "4" },
      submitted("n3"),
      answered(failed("conflict")),
    );
    expect(screen.view().expenseForm).toMatchObject({ what: " Bread ", amount: "4" });
    expect(screen.view().expenseForm?.problem).toStartWith("Your first entry was saved");
    expect(send(screen, submitted("n4"))).toEqual([
      { kind: "add-expense", expense: { ...BREAD, id: "n4", cents: 400 } },
    ]);
  });

  test("a form that was saved after all keeps the text typed since", () => {
    const screen = ready();
    fill(screen);
    send(
      screen,
      submitted("n1"),
      answered(failed("unreachable")),
      { kind: "amount-typed", text: "4" },
      {
        kind: "loaded",
        answer: { ok: true, value: { ...HOME, expenses: [{ ...DINNER, ...BREAD }] } },
      },
    );
    expect(screen.view().expenseForm?.amount).toBe("4");
    expect(screen.view().expenseForm?.problem).toStartWith("Your first entry was saved");
  });
});

describe("removing", () => {
  const ask = { kind: "removal-asked", id: DINNER.id } as const;
  const confirm = { kind: "removal-confirmed" } as const;

  test("asks for confirmation and can be cancelled", () => {
    const screen = ready();
    expect(send(screen, ask)).toEqual([]);
    expect(screen.view().removal).toEqual({
      id: DINNER.id,
      what: "Dinner",
      amount: "12.50 EUR",
      problem: null,
      removing: false,
    });
    send(screen, { kind: "removal-cancelled" });
    expect(screen.view().removal).toBeNull();
    expect(send(screen, confirm)).toEqual([]);
  });

  test("removes the expense, also if it is already gone", () => {
    for (const answer of [DONE, failed("not-found")]) {
      const screen = ready();
      expect(send(screen, ask, confirm)).toEqual([{ kind: "remove-expense", id: DINNER.id }]);
      // The dialog cannot be closed before the answer.
      expect(send(screen, confirm)).toEqual([]);
      send(screen, { kind: "removal-cancelled" });
      expect(screen.view().removal?.removing).toBe(true);

      expect(send(screen, removed(answer))).toEqual([{ kind: "load" }]);
      const { removal, message } = screen.view();
      expect({ answer, removal, message }).toEqual({
        answer,
        removal: null,
        message: "Removed: Dinner",
      });
    }
  });

  test("a failure is shown in the dialog and can be retried", () => {
    const screen = ready();
    send(screen, ask, confirm, removed(failed("unreachable")));
    expect(screen.view().removal).toMatchObject({
      problem: "The server did not respond. Try again.",
      removing: false,
    });
    expect(send(screen, confirm)).toEqual([{ kind: "remove-expense", id: DINNER.id }]);
  });
});
