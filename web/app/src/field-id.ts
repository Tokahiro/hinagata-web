import type { Field } from "@app/presentation";

/** The id of the element that gets the focus when `field` has an error. */
export function fieldId(field: Field): string {
  return `field-${field}`;
}

export function errorId(field: Field): string {
  return `error-${field}`;
}
