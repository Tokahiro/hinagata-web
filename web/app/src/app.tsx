import { NO_PEOPLE_HINT, type ScreenView } from "@app/presentation";
import { onSettled, Show } from "solid-js";

import { PaymentList } from "./balances/payment-list.tsx";
import { ExpenseForm } from "./expenses/expense-form.tsx";
import { ExpenseList } from "./expenses/expense-list.tsx";
import { RemovalDialog } from "./expenses/removal-dialog.tsx";
import { PersonForm } from "./people/person-form.tsx";
import { PersonList } from "./people/person-list.tsx";
import type { Send } from "./program.ts";

export function App(props: { readonly view: ScreenView; readonly send: Send }) {
  return (
    <>
      <header>
        <h1 id="title" tabindex="-1">
          Expenses
        </h1>
      </header>
      <div role="status">
        <Show when={props.view.notice}>
          {(notice) => <Notice text={notice()} send={props.send} />}
        </Show>
      </div>
      <main aria-busy={props.view.loading ? "true" : "false"}>
        <Show when={props.view.household} fallback={<Waiting loading={props.view.loading} />}>
          {(household) => (
            <>
              <section class="payments" aria-labelledby="payments-title">
                <h2 id="payments-title">Who pays whom</h2>
                <PaymentList payments={household().payments} />
              </section>
              <section class="add" aria-labelledby="add-title">
                <h2 id="add-title">Add an expense</h2>
                <Show
                  when={props.view.expenseForm}
                  fallback={<p class="quiet">{NO_PEOPLE_HINT}</p>}
                >
                  {(form) => <ExpenseForm form={form()} send={props.send} />}
                </Show>
              </section>
              <section class="people" aria-labelledby="people-title">
                <h2 id="people-title">People</h2>
                <PersonList people={household().people} />
                <PersonForm form={props.view.personForm} send={props.send} />
              </section>
              <section class="expenses" aria-labelledby="expenses-title">
                <h2 id="expenses-title" tabindex="-1">
                  All expenses
                </h2>
                <ExpenseList expenses={household().expenses} send={props.send} />
              </section>
            </>
          )}
        </Show>
      </main>
      <p class="message" role="status">
        {props.view.message}
      </p>
      <RemovalDialog removal={props.view.removal} send={props.send} />
    </>
  );
}

function Notice(props: { readonly text: string; readonly send: Send }) {
  let notice!: HTMLDivElement;
  // Without this, the focus is lost when the notice goes away with its button.
  onSettled(() => () => {
    if (notice.contains(document.activeElement)) document.getElementById("title")?.focus();
  });
  return (
    <div class="notice" ref={(element) => (notice = element)}>
      <p>{props.text}</p>
      <button type="button" onClick={() => props.send({ kind: "refresh" })}>
        Try again
      </button>
    </div>
  );
}

/** When loading has failed, the notice above the page says why. */
function Waiting(props: { readonly loading: boolean }) {
  return (
    <Show when={props.loading}>
      <p class="quiet">Loading…</p>
    </Show>
  );
}
