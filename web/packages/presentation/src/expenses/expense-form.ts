import { type Checked, errorOf, type FieldError, type Form } from "../form.ts";
import type { NewExpense, Person } from "../household.ts";
import { parseCents } from "../money.ts";
import { textError } from "../text.ts";

export type ExpenseDraft = {
  readonly what: string;
  readonly amount: string;
  /** The id of a person, or "" if none is selected. */
  readonly paidBy: string;
  /** The ids of the people who do not share it, so that new people share by default. */
  readonly leftOut: readonly string[];
};

export type ExpenseFormView = {
  readonly what: string;
  readonly whatError: string | null;
  readonly amount: string;
  readonly amountError: string | null;
  /** The id of a person, or "" if none is selected. */
  readonly paidBy: string;
  readonly payers: readonly Person[];
  readonly payerError: string | null;
  readonly sharers: readonly (Person & { readonly shares: boolean })[];
  readonly sharersError: string | null;
  readonly problem: string | null;
  readonly saving: boolean;
};

export const MAX_EXPENSE_CHARACTERS = 80;
export const MAX_EXPENSE_CENTS = 100_000_000;

/** Shown instead of the form while there are no people. */
export const NO_PEOPLE_HINT = "Add a person first.";

export const NO_EXPENSE: ExpenseDraft = { what: "", amount: "", paidBy: "", leftOut: [] };

export function toggled(draft: ExpenseDraft, id: string): readonly string[] {
  return draft.leftOut.includes(id)
    ? draft.leftOut.filter((other) => other !== id)
    : [...draft.leftOut, id];
}

export function checkExpense(
  draft: ExpenseDraft,
  people: readonly Person[],
): Checked<Omit<NewExpense, "id">> {
  const what = draft.what.trim();
  const cents = parseCents(draft.amount);
  const { paidBy } = draft;
  const ids = people.map((person) => person.id);
  const sharedBy = ids.filter((id) => !draft.leftOut.includes(id));

  // In the order of the fields, because the first one gets the focus.
  const errors: FieldError[] = [];
  const whatError = textError(what, MAX_EXPENSE_CHARACTERS, "Say what it was for.");
  if (whatError !== null) errors.push({ field: "what", text: whatError });
  if (cents === null) {
    errors.push({ field: "amount", text: "Type an amount such as 12.50." });
  } else if (cents < 1 || cents > MAX_EXPENSE_CENTS) {
    const most = (MAX_EXPENSE_CENTS / 100).toFixed(2);
    errors.push({ field: "amount", text: `Type an amount from 0.01 to ${most}.` });
  }
  if (!ids.includes(paidBy)) errors.push({ field: "payer", text: "Choose who paid." });
  if (sharedBy.length === 0) {
    errors.push({ field: "sharers", text: "Choose at least one person." });
  }
  if (cents === null || errors.length > 0) return { ok: false, errors };
  return { ok: true, value: { what, cents, paidBy, sharedBy } };
}

export function expenseFormView(
  form: Form<ExpenseDraft>,
  people: readonly Person[],
): ExpenseFormView {
  const { what, amount, paidBy, leftOut } = form.draft;
  return {
    what,
    whatError: errorOf(form, "what"),
    amount,
    amountError: errorOf(form, "amount"),
    paidBy,
    payers: people,
    payerError: errorOf(form, "payer"),
    sharers: people.map(({ id, name }) => ({ id, name, shares: !leftOut.includes(id) })),
    sharersError: errorOf(form, "sharers"),
    problem: form.problem,
    saving: form.saving,
  };
}
