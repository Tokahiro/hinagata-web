import type { ExpenseRow } from "@app/presentation";
import { For } from "solid-js";

import type { Send } from "../program.ts";

type ExpenseListProps = { readonly expenses: readonly ExpenseRow[]; readonly send: Send };

export function ExpenseList(props: ExpenseListProps) {
  return (
    <ul>
      <For
        each={props.expenses}
        keyed={(row) => row.id}
        fallback={<li class="quiet">There are no expenses yet.</li>}
      >
        {(row) => (
          <li class="row expense">
            <div class="text">
              <strong>{row().what}</strong>
              <p class="quiet">
                {row().paidBy} paid for {row().sharedBy}, {row().day}
              </p>
            </div>
            <span class="amount">{row().amount}</span>
            <button
              type="button"
              class="plain"
              aria-label={`Remove ${row().what}`}
              onClick={() => props.send({ kind: "removal-asked", id: row().id })}
            >
              Remove
            </button>
          </li>
        )}
      </For>
    </ul>
  );
}
