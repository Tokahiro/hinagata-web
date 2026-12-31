import type { Household } from "../household.ts";
import { showCents } from "../money.ts";

export type PersonRow = {
  readonly id: string;
  readonly name: string;
  readonly standing: "gets-back" | "owes" | "even";
  /** Such as "gets back 12.50 EUR". */
  readonly balance: string;
};

export function personRows(household: Household): PersonRow[] {
  const cents = new Map(household.balances.map((balance) => [balance.person, balance.cents]));
  return household.people.map(({ id, name }) => ({
    id,
    name,
    ...standing(cents.get(id) ?? 0, household.currency),
  }));
}

function standing(cents: number, currency: string): Pick<PersonRow, "standing" | "balance"> {
  const amount = showCents(Math.abs(cents), currency);
  if (cents > 0) return { standing: "gets-back", balance: `gets back ${amount}` };
  if (cents < 0) return { standing: "owes", balance: `owes ${amount}` };
  return { standing: "even", balance: "is even" };
}
