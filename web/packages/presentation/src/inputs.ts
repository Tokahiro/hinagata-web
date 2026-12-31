import type { LastSeen } from "./data.ts";
import type { Answer } from "./effects.ts";
import type { Household } from "./household.ts";

/** Events from the user and the device, and answers to effects. */
export type Input =
  /** Must be the first input. */
  | { readonly kind: "opened"; readonly online: boolean; readonly lastSeen: LastSeen | null }
  | { readonly kind: "online-changed"; readonly online: boolean }
  /** The user retries or returns to the tab. */
  | { readonly kind: "refresh" }
  | { readonly kind: "loaded"; readonly answer: Answer<Household> }
  | { readonly kind: "name-typed"; readonly text: string }
  /** `newId` is a new UUID. A retry ignores it and uses the id of the first attempt. */
  | { readonly kind: "person-submitted"; readonly newId: string }
  | { readonly kind: "person-answered"; readonly answer: Answer }
  | { readonly kind: "what-typed"; readonly text: string }
  | { readonly kind: "amount-typed"; readonly text: string }
  | { readonly kind: "payer-picked"; readonly id: string }
  | { readonly kind: "sharer-toggled"; readonly id: string }
  | { readonly kind: "expense-submitted"; readonly newId: string }
  | { readonly kind: "expense-answered"; readonly answer: Answer }
  | { readonly kind: "removal-asked"; readonly id: string }
  | { readonly kind: "removal-cancelled" }
  | { readonly kind: "removal-confirmed" }
  | { readonly kind: "removal-answered"; readonly answer: Answer };
