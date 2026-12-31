import { render } from "@solidjs/web";

import { App } from "./app.tsx";
import { openScreen } from "./bridge.ts";

const { view, send } = openScreen();
render(() => <App view={view()} send={send} />, document.getElementById("root")!);
