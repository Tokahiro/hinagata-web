import { newId } from "@app/adapter-browser";
import type { ExpenseFormView } from "@app/presentation";
import { For } from "solid-js";

import { errorId, fieldId } from "../field-id.ts";
import { FieldError, Problem, TextField } from "../form.tsx";
import type { Send } from "../program.ts";

export function ExpenseForm(props: { readonly form: ExpenseFormView; readonly send: Send }) {
  const submit = (event: SubmitEvent) => {
    event.preventDefault();
    props.send({ kind: "expense-submitted", newId: newId() });
  };
  return (
    <form novalidate onSubmit={submit}>
      <TextField
        field="what"
        label="What for"
        value={props.form.what}
        error={props.form.whatError}
        onTyped={(text) => props.send({ kind: "what-typed", text })}
      />
      <TextField
        field="amount"
        label="Amount"
        inputmode="decimal"
        value={props.form.amount}
        error={props.form.amountError}
        onTyped={(text) => props.send({ kind: "amount-typed", text })}
      />
      <div class="field">
        <label for={fieldId("payer")}>Who paid</label>
        <select
          id={fieldId("payer")}
          value={props.form.paidBy}
          aria-invalid={props.form.payerError === null ? "false" : "true"}
          aria-describedby={errorId("payer")}
          onChange={(event) => props.send({ kind: "payer-picked", id: event.currentTarget.value })}
        >
          <option value="">Choose a person</option>
          <For each={props.form.payers} keyed={(person) => person.id}>
            {(person) => <option value={person().id}>{person().name}</option>}
          </For>
        </select>
        <FieldError field="payer" text={props.form.payerError} />
      </div>
      <fieldset id={fieldId("sharers")} tabindex="-1" aria-describedby={errorId("sharers")}>
        <legend>Who shares it</legend>
        <For each={props.form.sharers} keyed={(person) => person.id}>
          {(person) => (
            <label class="choice">
              <input
                type="checkbox"
                checked={person().shares}
                onChange={() => props.send({ kind: "sharer-toggled", id: person().id })}
              />
              <span class="text">{person().name}</span>
            </label>
          )}
        </For>
        <FieldError field="sharers" text={props.form.sharersError} />
      </fieldset>
      <Problem text={props.form.problem} />
      <button type="submit" class="primary">
        {props.form.saving ? "Saving…" : "Add expense"}
      </button>
    </form>
  );
}
