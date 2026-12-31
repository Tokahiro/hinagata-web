import { expect, test } from "bun:test";

import type { Input } from "@app/presentation";

import { DONE, failed, HOME, ready, send } from "./driver.ts";

const typed = (text: string): Input => ({ kind: "name-typed", text });
const submitted = (newId: string): Input => ({ kind: "person-submitted", newId });
const answered = (answer: typeof DONE): Input => ({ kind: "person-answered", answer });

test("a person is added with a trimmed name, and the data is reloaded", () => {
  const screen = ready();
  expect(send(screen, typed(" Cy "), submitted("n1"))).toEqual([
    { kind: "add-person", person: { id: "n1", name: "Cy" } },
  ]);
  expect(screen.view().personForm).toMatchObject({ name: " Cy ", saving: true });
  // A second submit while saving is ignored.
  expect(send(screen, submitted("n2"))).toEqual([]);

  expect(send(screen, answered(DONE))).toEqual([{ kind: "load" }]);
  expect(screen.view().personForm).toEqual({
    name: "",
    nameError: null,
    problem: null,
    saving: false,
  });
  expect(screen.view().message).toBe("Added: Cy");
});

test("an invalid name shows an error until the user types", () => {
  const screen = ready();
  expect(send(screen, typed("  "), submitted("n1"))).toEqual([{ kind: "focus", field: "name" }]);
  expect(screen.view().personForm.nameError).toBe("Type a name.");
  send(screen, typed("C"));
  expect(screen.view().personForm.nameError).toBeNull();
  send(screen, typed("x".repeat(41)), submitted("n1"));
  expect(screen.view().personForm.nameError).toContain("at most 40");
});

test("a rejected name keeps the text and shows the reason", () => {
  const screen = ready();
  send(screen, typed("anna"), submitted("n1"), answered(failed("name-taken")));
  expect(screen.view().personForm).toMatchObject({
    name: "anna",
    nameError: "There is a person with this name.",
    saving: false,
  });

  const failure = { kind: "invalid", message: "This name is not possible." } as const;
  send(screen, submitted("n2"), answered({ ok: false, failure }));
  expect(screen.view().personForm.problem).toBe("This name is not possible.");
});

test("a rejected name does not mark a name typed since", () => {
  const screen = ready();
  send(screen, typed("anna"), submitted("n1"), typed("Di"), answered(failed("name-taken")));
  expect(screen.view().personForm).toMatchObject({ name: "Di", nameError: null, saving: false });
  expect(screen.view().personForm.problem).toStartWith("Your first entry was not saved");
});

test("text typed while saving stays", () => {
  const screen = ready();
  send(screen, typed("Cy"), submitted("n1"), typed("Di"), answered(DONE));
  expect(screen.view().personForm.name).toBe("Di");
  expect(screen.view().message).toBe("Added: Cy");
  expect(send(screen, submitted("n2"))).toEqual([
    { kind: "add-person", person: { id: "n2", name: "Di" } },
  ]);
});

test("a person whose answer was lost is found after the reload", () => {
  const screen = ready();
  send(screen, typed("Cy"), submitted("n1"), answered(failed("unreachable")));
  expect(screen.view().personForm.problem).toContain("The server did not respond");
  const people = [...HOME.people, { id: "n1", name: "Cy" }];
  send(screen, { kind: "loaded", answer: { ok: true, value: { ...HOME, people } } });
  expect(screen.view().personForm).toMatchObject({ name: "", problem: null });
  expect(screen.view().message).toBe("Added: Cy");
});
