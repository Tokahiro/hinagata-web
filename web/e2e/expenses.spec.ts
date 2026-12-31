import type { Page } from "@playwright/test";

import { expect, test } from "./server.ts";

const section = (page: Page, name: string) => page.getByRole("region", { name });

async function addPerson(page: Page, name: string) {
  await page.getByLabel("Name").fill(name);
  await page.getByRole("button", { name: "Add person" }).click();
  await expect(
    section(page, "People").getByRole("listitem").filter({ hasText: name }),
  ).toBeVisible();
}

test("add people and expenses, settle, and open offline", async ({ page, context }) => {
  // The browser also logs violations of the Content-Security-Policy as errors.
  const errors: string[] = [];
  page.on("pageerror", (error) => errors.push(error.message));
  page.on("console", (message) => {
    if (message.type() === "error") errors.push(message.text());
  });

  await page.goto("/");
  await expect(section(page, "Add an expense")).toContainText("Add a person first.");
  await addPerson(page, "Anna");
  await addPerson(page, "Bo");

  const add = page.getByRole("button", { name: "Add expense" });
  await add.click();
  await expect(page.getByLabel("What for")).toBeFocused();
  await expect(page.getByText("Say what it was for.")).toBeVisible();
  await page.getByLabel("What for").fill("Dinner");
  await page.getByLabel("Amount").fill("12,50");
  await page.getByLabel("Who paid").selectOption("Anna");
  await add.click();

  const payments = section(page, "Who pays whom");
  const expenses = section(page, "All expenses");
  await expect(page.getByText("Added: Dinner")).toBeVisible();
  await expect(payments.getByRole("listitem")).toHaveText("Bo pays Anna6.25 EUR");
  await expect(page.getByLabel("What for")).toHaveValue("");

  await page.reload();
  await expect(expenses.getByRole("listitem")).toContainText("Anna paid for everyone");
  const width = await page.evaluate(() => document.documentElement.scrollWidth);
  expect(width).toBeLessThanOrEqual(page.viewportSize()!.width);

  const remove = expenses.getByRole("button", { name: "Remove Dinner" });
  const dialog = page.getByRole("dialog", { name: "Remove this expense?" });
  await remove.click();
  await expect(dialog).toContainText("Dinner, 12.50 EUR");
  await page.keyboard.press("Escape");
  await expect(dialog).toBeHidden();
  await expect(remove).toBeFocused();
  await remove.click();
  await dialog.getByRole("button", { name: "Remove" }).click();
  await expect(dialog).toBeHidden();
  await expect(expenses).toContainText("There are no expenses yet.");
  await expect(page.getByRole("heading", { name: "All expenses" })).toBeFocused();
  await expect(payments).toContainText("Nobody owes anything.");
  expect(errors).toEqual([]);

  await page.evaluate(() => navigator.serviceWorker.ready);
  await context.setOffline(true);
  await page.reload();
  const offline = page.getByText(/You are offline\. You see the data from \d\d:\d\d\./);
  await expect(offline).toBeVisible();
  await expect(section(page, "People")).toContainText("Bo");
  await page.getByLabel("Name").fill("Cleo");
  await page.getByRole("button", { name: "Add person" }).click();
  await expect(page.getByText("The server did not respond")).toBeVisible();
  await expect(page.getByLabel("Name")).toHaveValue("Cleo");

  await context.setOffline(false);
  await expect(offline).toBeHidden();
  await page.getByRole("button", { name: "Add person" }).click();
  await expect(section(page, "People")).toContainText("Cleo");
});
