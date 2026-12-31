const MONTHS = "Jan Feb Mar Apr May Jun Jul Aug Sep Oct Nov Dec".split(" ");

/** Formats "25 Dec 2026" in the time zone of the device. */
export function showDay(at: number): string {
  const date = new Date(at);
  return `${date.getDate()} ${MONTHS[date.getMonth()]} ${date.getFullYear()}`;
}

/** Formats "12:40", or "24 Dec 2026, 12:40" if it is not today. */
export function showTime(at: number, now: number): string {
  const date = new Date(at);
  const time = `${two(date.getHours())}:${two(date.getMinutes())}`;
  const day = showDay(at);
  return day === showDay(now) ? time : `${day}, ${time}`;
}

function two(part: number): string {
  return String(part).padStart(2, "0");
}
