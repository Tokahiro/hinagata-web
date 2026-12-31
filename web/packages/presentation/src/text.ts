/** Checks that the trimmed `text` has 1 to `max` characters. Returns the error message or null. */
export function textError(text: string, max: number, missing: string): string | null {
  if (text === "") return missing;
  // Count code points, not UTF-16 units, as the server does.
  const { length } = [...text];
  if (length > max) return `Use at most ${max} characters. You have ${length}.`;
  if (/\p{Cc}/u.test(text)) return "Remove the line breaks and other control characters.";
  return null;
}
