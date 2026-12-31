# ADR 2: Solid 2 for the front end

Accepted, 2026-12-25.

## Context

`@app/presentation` calculates the whole view as plain data. The UI library only renders it, so it
should be small and easy to replace.

## Options

Each size is the JavaScript of the same page, a list with a text field, built with Vite and
compressed with gzip (measured on 2026-12-27).

- **React 19.3.1:** 67.6 kB. It has the most libraries and the most developers.
- **Vue 3.5:** 22.5 kB.
- **Svelte 5:** 15.7 kB. In the
  [js-framework-benchmark](https://krausest.github.io/js-framework-benchmark/2026/chrome158.html) it
  is about as fast as Solid, and its page is smaller (9.7 against 20.3 kB, with a release candidate
  of Solid 2). It uses its own file format, `.svelte`.
- **Solid 2.0.6:** 13.8 kB. Components are TSX files.

## Decision

Solid 2. Svelte is technically as good. The owner prefers TSX to a separate file format.

Only `web/app` depends on Solid.

## Consequences

- Solid 2 became stable in November 2026, and some libraries support only Solid 1. Check the peer
  dependencies before you add one.
- The view is a new object after each input. A `<For>` without `keyed` therefore rebuilds all rows,
  and the focus is lost. A lint rule requires `keyed`.
