import {
  type Answer,
  type Household,
  isHousehold,
  type NewExpense,
  type NewPerson,
} from "@app/presentation";

import { failureOf } from "./failure.ts";
import type {
  AddPersonData,
  GetHouseholdData,
  GetHouseholdResponse,
  PutExpenseData,
  RemoveExpenseData,
} from "./generated/index.ts";

/** Longer than REQUEST_TIMEOUT in adapter-http. */
const TIMEOUT_MS = 10_000;

const HOUSEHOLD: GetHouseholdData["url"] = "/api/household";
const PEOPLE: AddPersonData["url"] = "/api/people";
const EXPENSE: PutExpenseData["url"] & RemoveExpenseData["url"] = "/api/expenses/{id}";

export async function loadHousehold(): Promise<Answer<Household>> {
  const answer = await call("GET", HOUSEHOLD);
  if (!answer.ok) return answer;
  // Fails to compile when openapi.json and the types of `presentation` differ.
  const household: Household = answer.value.body as GetHouseholdResponse;
  if (!isHousehold(household)) return { ok: false, failure: { kind: "broken" } };
  return { ok: true, value: household };
}

export async function addPerson({ id, name }: NewPerson): Promise<Answer> {
  const body: AddPersonData["body"] = { id, name };
  return saved(await call("POST", PEOPLE, body), id);
}

export async function addExpense(expense: NewExpense): Promise<Answer> {
  const { id, what, cents, paidBy, sharedBy } = expense;
  const body: PutExpenseData["body"] = { what, cents, paidBy, sharedBy: [...sharedBy] };
  return saved(await call("PUT", expenseUrl(id), body), id);
}

export async function removeExpense(id: string): Promise<Answer> {
  return done(await call("DELETE", expenseUrl(id)), ({ status }) => status === 204);
}

function expenseUrl(id: string): string {
  return EXPENSE.replace("{id}", encodeURIComponent(id));
}

/** The server responds with the saved object. */
function saved(answer: Answer<Reply>, id: string): Answer {
  return done(answer, ({ body }) => (body as { id?: unknown } | null)?.id === id);
}

/** The status is not enough, because the login page of a proxy can have status 200. */
function done(answer: Answer<Reply>, isDone: (reply: Reply) => boolean): Answer {
  if (!answer.ok) return answer;
  return isDone(answer.value)
    ? { ok: true, value: null }
    : { ok: false, failure: { kind: "broken" } };
}

interface Reply {
  status: number;
  /** The parsed JSON, or null if it is not JSON. */
  body: unknown;
}

/** Never throws, because the form stays in "saving" until it gets an answer. */
async function call(method: string, url: string, content?: object): Promise<Answer<Reply>> {
  let response: Response;
  let text: string;
  try {
    response = await fetch(url, {
      method,
      // The API never redirects, but a proxy can redirect to its login page.
      redirect: "error",
      signal: AbortSignal.timeout(TIMEOUT_MS),
      ...(content && {
        body: JSON.stringify(content),
        headers: { "content-type": "application/json" },
      }),
    });
    text = await response.text();
  } catch {
    return { ok: false, failure: { kind: "unreachable" } };
  }
  const body = parse(text);
  if (!response.ok) return { ok: false, failure: failureOf(body) };
  return { ok: true, value: { status: response.status, body } };
}

function parse(text: string): unknown {
  try {
    return JSON.parse(text);
  } catch {
    return null;
  }
}
