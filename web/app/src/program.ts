import { addExpense, addPerson, loadHousehold, removeExpense } from "@app/adapter-api";
import {
  isOnline,
  keepLastSeen,
  now,
  onOnlineChange,
  onReturn,
  readLastSeen,
} from "@app/adapter-browser";
import { type Effect, type Input, Screen, type ScreenView } from "@app/presentation";

import { fieldId } from "./field-id.ts";

export type Send = (input: Input) => void;

/** Connects the screen to the adapters. Calls `show` with each new view, before the effects run. */
export function start(show: (view: ScreenView) => void): Send {
  const screen = new Screen();
  const send: Send = (input) => {
    const effects = screen.handle(input, now());
    show(screen.view());
    for (const effect of effects) void run(effect, send);
  };
  onOnlineChange((online) => send({ kind: "online-changed", online }));
  onReturn(() => send({ kind: "refresh" }));
  send({ kind: "opened", online: isOnline(), lastSeen: readLastSeen() });
  return send;
}

async function run(effect: Effect, send: Send): Promise<void> {
  switch (effect.kind) {
    case "load":
      return send({ kind: "loaded", answer: await loadHousehold() });
    case "keep":
      return keepLastSeen(effect.lastSeen);
    case "add-person":
      return send({ kind: "person-answered", answer: await addPerson(effect.person) });
    case "add-expense":
      return send({ kind: "expense-answered", answer: await addExpense(effect.expense) });
    case "remove-expense":
      return send({ kind: "removal-answered", answer: await removeExpense(effect.id) });
    case "focus":
      return document.getElementById(fieldId(effect.field))?.focus();
  }
}
