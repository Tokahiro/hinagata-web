import type { PaymentRow } from "@app/presentation";
import { For } from "solid-js";

export function PaymentList(props: { readonly payments: readonly PaymentRow[] }) {
  return (
    <ul>
      <For
        each={props.payments}
        keyed={(row) => row.id}
        fallback={<li class="quiet">Nobody owes anything.</li>}
      >
        {(row) => (
          <li class="row">
            <span class="text">
              {row().from} pays {row().to}
            </span>
            <strong class="amount">{row().amount}</strong>
          </li>
        )}
      </For>
    </ul>
  );
}
