import {
  type Answer,
  type Effect,
  type Failure,
  type Household,
  type Input,
  Screen,
} from "@app/presentation";

export const NOON = Date.UTC(2026, 11, 25, 12, 40);

export const ANNA = { id: "p1", name: "Anna" };
export const BO = { id: "p2", name: "Bo" };

export const DINNER = {
  id: "e1",
  what: "Dinner",
  cents: 1250,
  paidBy: ANNA.id,
  sharedBy: [ANNA.id, BO.id],
  addedAt: NOON,
};

export const HOME: Household = {
  currency: "EUR",
  people: [ANNA, BO],
  expenses: [DINNER],
  balances: [
    { person: ANNA.id, cents: 625 },
    { person: BO.id, cents: -625 },
  ],
  settlement: [{ from: BO.id, to: ANNA.id, cents: 625 }],
};

export const DONE: Answer = { ok: true, value: null };

export function failed(kind: Exclude<Failure["kind"], "invalid">): Answer<never> {
  return { ok: false, failure: { kind } };
}

/** Sends the inputs at noon and returns the effects of the last one. */
export function send(screen: Screen, ...inputs: Input[]): readonly Effect[] {
  let effects: readonly Effect[] = [];
  for (const input of inputs) effects = screen.handle(input, NOON);
  return effects;
}

/** An online screen that shows `household`. */
export function ready(household = HOME): Screen {
  const screen = new Screen();
  send(
    screen,
    { kind: "opened", online: true, lastSeen: null },
    { kind: "loaded", answer: { ok: true, value: household } },
  );
  return screen;
}
