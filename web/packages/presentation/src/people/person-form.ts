import { type Checked, errorOf, type Form } from "../form.ts";
import { textError } from "../text.ts";

export type PersonDraft = { readonly name: string };

export type PersonFormView = {
  readonly name: string;
  readonly nameError: string | null;
  readonly problem: string | null;
  readonly saving: boolean;
};

export const MAX_NAME_CHARACTERS = 40;

export const NO_PERSON: PersonDraft = { name: "" };

export function checkPerson(draft: PersonDraft): Checked<{ readonly name: string }> {
  const name = draft.name.trim();
  const text = textError(name, MAX_NAME_CHARACTERS, "Type a name.");
  if (text !== null) return { ok: false, errors: [{ field: "name", text }] };
  return { ok: true, value: { name } };
}

export function personFormView(form: Form<PersonDraft>): PersonFormView {
  return {
    name: form.draft.name,
    nameError: errorOf(form, "name"),
    problem: form.problem,
    saving: form.saving,
  };
}
