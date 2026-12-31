import { type Household, nameOf } from "../household.ts";
import { showCents } from "../money.ts";
import { showDay } from "../time.ts";

export type ExpenseRow = {
  readonly id: string;
  readonly what: string;
  readonly amount: string;
  readonly paidBy: string;
  /** The names, or "everyone". */
  readonly sharedBy: string;
  readonly day: string;
};

export function expenseRows(household: Household): ExpenseRow[] {
  return household.expenses.map((expense) => ({
    id: expense.id,
    what: expense.what,
    amount: showCents(expense.cents, household.currency),
    paidBy: nameOf(household, expense.paidBy),
    sharedBy:
      expense.sharedBy.length === household.people.length
        ? "everyone"
        : expense.sharedBy.map((id) => nameOf(household, id)).join(", "),
    day: showDay(expense.addedAt),
  }));
}
