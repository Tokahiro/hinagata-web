export function isOnline(): boolean {
  return navigator.onLine;
}

export function onOnlineChange(listener: (online: boolean) => void): void {
  addEventListener("online", () => listener(true));
  addEventListener("offline", () => listener(false));
}

/** Calls `listener` when the user returns to the tab. */
export function onReturn(listener: () => void): void {
  document.addEventListener("visibilitychange", () => {
    if (document.visibilityState === "visible") listener();
  });
}
