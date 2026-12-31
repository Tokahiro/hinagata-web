import type { LastSeen } from "./data.ts";
import type { Field } from "./form.ts";
import type { NewExpense, NewPerson } from "./household.ts";

/**
 * What the caller must do. If an effect has an answer, the caller must always send it back, also
 * after a timeout.
 */
export type Effect =
  /** Answer: `loaded`. */
  | { readonly kind: "load" }
  /** Store it on the device. The next start passes it to `opened`. */
  | { readonly kind: "keep"; readonly lastSeen: LastSeen }
  /** Answer: `person-answered`. */
  | { readonly kind: "add-person"; readonly person: NewPerson }
  /** Answer: `expense-answered`. */
  | { readonly kind: "add-expense"; readonly expense: NewExpense }
  /** Answer: `removal-answered`. */
  | { readonly kind: "remove-expense"; readonly id: string }
  /** Move the focus to the first field with an error. */
  | { readonly kind: "focus"; readonly field: Field };

export type Answer<Value = null> =
  { readonly ok: true; readonly value: Value } | { readonly ok: false; readonly failure: Failure };

export type Failure =
  /** No answer. The server may still have saved the change. */
  | { readonly kind: "unreachable" }
  /** A value is not valid. `message` is for the user. */
  | { readonly kind: "invalid"; readonly message: string }
  | { readonly kind: "name-taken" }
  /** The id is already used for something else. */
  | { readonly kind: "conflict" }
  | { readonly kind: "not-found" }
  /** An internal error of the server, or an invalid answer. */
  | { readonly kind: "broken" };
