import type { RemovalView } from "@app/presentation";
import { createEffect } from "solid-js";

import { Problem } from "../form.tsx";
import type { Send } from "../program.ts";

type RemovalDialogProps = { readonly removal: RemovalView | null; readonly send: Send };

/** Always in the DOM, so that the browser can restore the focus when the dialog closes. */
export function RemovalDialog(props: RemovalDialogProps) {
  let dialog!: HTMLDialogElement;
  createEffect(
    () => props.removal,
    (removal, before) => {
      if (removal && !dialog.open) dialog.showModal();
      if (!removal) dialog.close();
      // The button that opened the dialog is removed together with the expense.
      if (!removal && before?.removing) document.getElementById("expenses-title")?.focus();
    },
  );

  const cancel = () => props.send({ kind: "removal-cancelled" });
  const onCancel = (event: Event) => {
    event.preventDefault();
    cancel();
  };
  // Browsers can close the dialog without a cancel event, such as at a second Escape.
  const onClose = () => {
    if (!props.removal) return;
    cancel();
    if (props.removal) dialog.showModal();
  };

  return (
    <dialog
      ref={(element) => (dialog = element)}
      aria-labelledby="removal-title"
      onCancel={onCancel}
      onClose={onClose}
    >
      <h2 id="removal-title">Remove this expense?</h2>
      <p>
        {props.removal?.what}, <span class="amount">{props.removal?.amount}</span>
      </p>
      <Problem text={props.removal?.problem ?? null} />
      <div class="actions">
        <button type="button" onClick={cancel}>
          Cancel
        </button>
        <button
          type="button"
          class="danger"
          onClick={() => props.send({ kind: "removal-confirmed" })}
        >
          {props.removal?.removing ? "Removing…" : "Remove"}
        </button>
      </div>
    </dialog>
  );
}
