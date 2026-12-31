/**
 * Parses "12", "12.5", "12,50" or "12.50" into cents. Returns null for other text, also with a sign
 * or a thousands separator: "1.000" is ambiguous.
 */
export function parseCents(text: string): number | null {
  const parts = /^(\d+)(?:[.,](\d{1,2}))?$/.exec(text.trim());
  if (!parts) return null;
  return Number(parts[1]) * 100 + Number((parts[2] ?? "").padEnd(2, "0"));
}

/** Formats "-12.50 EUR". */
export function showCents(cents: number, currency: string): string {
  const size = Math.abs(cents);
  const part = String(size % 100).padStart(2, "0");
  return `${cents < 0 ? "-" : ""}${Math.floor(size / 100)}.${part} ${currency}`;
}
