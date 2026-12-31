import { type Household, nameOf } from "../household.ts";
import { showCents } from "../money.ts";

export type PaymentRow = {
  readonly id: string;
  readonly from: string;
  readonly to: string;
  readonly amount: string;
};

export function paymentRows(household: Household): PaymentRow[] {
  return household.settlement.map(({ from, to, cents }) => ({
    // Unique, because a settlement has at most one payment between two people.
    id: `${from} ${to}`,
    from: nameOf(household, from),
    to: nameOf(household, to),
    amount: showCents(cents, household.currency),
  }));
}
