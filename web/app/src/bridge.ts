// Connects the program to Solid. Only this file, main.tsx and the components depend on it.

import { Screen, type ScreenView } from "@app/presentation";
import { type Accessor, createSignal, flush } from "solid-js";

import { type Send, start } from "./program.ts";

export function openScreen(): { readonly view: Accessor<ScreenView>; readonly send: Send } {
  const [view, setView] = createSignal(new Screen().view());
  const send = start((next) => {
    setView(next);
    // Render now, because the next effect can move the focus to a new element.
    flush();
  });
  return { view, send };
}
