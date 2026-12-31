import type { PersonRow } from "@app/presentation";
import { For } from "solid-js";

export function PersonList(props: { readonly people: readonly PersonRow[] }) {
  return (
    <ul>
      <For
        each={props.people}
        keyed={(row) => row.id}
        fallback={<li class="quiet">Nobody is here yet.</li>}
      >
        {(row) => (
          <li class="row">
            <span class="text">{row().name}</span>
            <span class={["amount", row().standing]}>{row().balance}</span>
          </li>
        )}
      </For>
    </ul>
  );
}
