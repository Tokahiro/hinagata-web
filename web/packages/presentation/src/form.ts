import type { Answer, Effect, Failure } from "./effects.ts";

export type Field = "name" | "what" | "amount" | "payer" | "sharers";

export type FieldError = { readonly field: Field; readonly text: string };

export type Form<Draft> = {
  readonly draft: Draft;
  readonly errors: readonly FieldError[];
  /** An error that belongs to no field. */
  readonly problem: string | null;
  readonly saving: boolean;
  /** The last attempt to save. After a lost answer, the retry uses the same id. */
  readonly attempt: { readonly id: string; readonly draft: Draft } | null;
};

export type Checked<Value> =
  | { readonly ok: true; readonly value: Value }
  | { readonly ok: false; readonly errors: readonly FieldError[] };

const ALREADY_SAVED = "Your first entry was saved. Save again only to add another one.";
const NAME_TAKEN =
  "Your first entry was not saved, because its name is taken. Save again to add this one.";

export function emptyForm<Draft>(draft: Draft): Form<Draft> {
  return { draft, errors: [], problem: null, saving: false, attempt: null };
}

export function errorOf(form: Form<unknown>, field: Field): string | null {
  return form.errors.find((error) => error.field === field)?.text ?? null;
}

export function edit<Draft>(form: Form<Draft>, field: Field, change: Partial<Draft>): Form<Draft> {
  const errors = form.errors.filter((error) => error.field !== field);
  return { ...form, draft: { ...form.draft, ...change }, errors };
}

export function submit<Draft, Value>(
  form: Form<Draft>,
  checked: Checked<Value>,
  newId: string,
  send: (id: string, value: Value) => Effect,
): [Form<Draft>, Effect[]] {
  if (form.saving) return [form, []];
  if (!checked.ok) {
    const focus = checked.errors.slice(0, 1).map(({ field }): Effect => ({ kind: "focus", field }));
    return [{ ...form, errors: checked.errors, problem: null }, focus];
  }
  const id = form.attempt?.id ?? newId;
  const attempt = { id, draft: form.draft };
  const saving = { ...form, errors: [], problem: null, saving: true, attempt };
  return [saving, [send(id, checked.value)]];
}

export function answered<Draft>(form: Form<Draft>, empty: Draft, answer: Answer): Form<Draft> {
  if (answer.ok) return saved(form, empty, null);
  const open = { ...form, saving: false };
  switch (answer.failure.kind) {
    case "name-taken":
      // The field can have another name by now.
      if (form.draft !== form.attempt?.draft) return { ...open, problem: NAME_TAKEN };
      return { ...open, errors: [{ field: "name", text: "There is a person with this name." }] };
    case "conflict":
      return { ...open, attempt: null, problem: ALREADY_SAVED };
    default:
      return { ...open, problem: problemOf(answer.failure) };
  }
}

/** The server saved the last attempt although its answer was lost. */
export function foundSaved<Draft>(form: Form<Draft>, empty: Draft): Form<Draft> {
  return saved(form, empty, ALREADY_SAVED);
}

/** Empties the form, but keeps what the user has typed since the last attempt. */
function saved<Draft>(form: Form<Draft>, empty: Draft, problem: string | null): Form<Draft> {
  if (form.draft === form.attempt?.draft) return emptyForm(empty);
  return { ...form, saving: false, attempt: null, problem };
}

function problemOf(failure: Failure): string {
  switch (failure.kind) {
    case "unreachable":
      return "The server did not respond. Save again: nothing is saved twice.";
    case "invalid":
      return failure.message;
    case "not-found":
      return "A person in this form is not in the household. Choose again.";
    default:
      return "The server has a problem. Your text stays here. Try again later.";
  }
}
