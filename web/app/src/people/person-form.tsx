import { newId } from "@app/adapter-browser";
import type { PersonFormView } from "@app/presentation";

import { Problem, TextField } from "../form.tsx";
import type { Send } from "../program.ts";

export function PersonForm(props: { readonly form: PersonFormView; readonly send: Send }) {
  const submit = (event: SubmitEvent) => {
    event.preventDefault();
    props.send({ kind: "person-submitted", newId: newId() });
  };
  return (
    <form novalidate onSubmit={submit}>
      <TextField
        field="name"
        label="Name"
        value={props.form.name}
        error={props.form.nameError}
        onTyped={(text) => props.send({ kind: "name-typed", text })}
      />
      <Problem text={props.form.problem} />
      <button type="submit">{props.form.saving ? "Saving…" : "Add person"}</button>
    </form>
  );
}
