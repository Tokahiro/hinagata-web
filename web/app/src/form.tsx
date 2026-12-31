import type { Field } from "@app/presentation";
import { Show } from "solid-js";

import { errorId, fieldId } from "./field-id.ts";

type TextFieldProps = {
  readonly field: Field;
  readonly label: string;
  readonly value: string;
  readonly error: string | null;
  readonly inputmode?: "decimal";
  readonly onTyped: (text: string) => void;
};

export function TextField(props: TextFieldProps) {
  return (
    <div class="field">
      <label for={fieldId(props.field)}>{props.label}</label>
      <input
        id={fieldId(props.field)}
        type="text"
        inputmode={props.inputmode}
        autocomplete="off"
        value={props.value}
        aria-invalid={props.error === null ? "false" : "true"}
        aria-describedby={errorId(props.field)}
        onInput={(event) => props.onTyped(event.currentTarget.value)}
      />
      <FieldError field={props.field} text={props.error} />
    </div>
  );
}

export function FieldError(props: { readonly field: Field; readonly text: string | null }) {
  return (
    <div id={errorId(props.field)}>
      <Problem text={props.text} />
    </div>
  );
}

/** Screen readers announce it immediately. */
export function Problem(props: { readonly text: string | null }) {
  return (
    <Show when={props.text}>
      {(text) => (
        <p class="problem" role="alert">
          {text()}
        </p>
      )}
    </Show>
  );
}
