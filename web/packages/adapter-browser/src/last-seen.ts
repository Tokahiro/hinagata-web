import { isHousehold, type LastSeen } from "@app/presentation";

const KEY = "app.last-seen";

/** Null if nothing is stored, or if another version stored it in another form. */
export function readLastSeen(): LastSeen | null {
  try {
    const kept = JSON.parse(localStorage.getItem(KEY) ?? "null");
    return Number.isFinite(kept?.seenAt) && isHousehold(kept.household) ? kept : null;
  } catch {
    return null;
  }
}

/** Storage can be full or disabled. Then the app has no data at the next offline start. */
export function keepLastSeen(lastSeen: LastSeen): void {
  try {
    localStorage.setItem(KEY, JSON.stringify(lastSeen));
  } catch (error) {
    console.warn("Cannot store the data for offline use:", error);
  }
}
