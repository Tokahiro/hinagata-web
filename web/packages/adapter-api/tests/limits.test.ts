import { expect, test } from "bun:test";

import { MAX_EXPENSE_CENTS, MAX_EXPENSE_CHARACTERS, MAX_NAME_CHARACTERS } from "@app/presentation";

import openapi from "../../../../openapi.json";

test("the forms and the API have the same limits", () => {
  const { NewExpense, NewPerson } = openapi.components.schemas;
  expect(MAX_NAME_CHARACTERS).toBe(NewPerson.properties.name.maxLength);
  expect(MAX_EXPENSE_CHARACTERS).toBe(NewExpense.properties.what.maxLength);
  expect(MAX_EXPENSE_CENTS).toBe(NewExpense.properties.cents.maximum);
});
