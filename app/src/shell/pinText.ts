import type { PinStatus } from "../api";

/** Why a PIN that was tried did not open anything. */
export function refusal(status: PinStatus): string {
  if (status.locked_until_ms === null) return "Wrong PIN.";
  const until = new Date(status.locked_until_ms).toLocaleTimeString([], {
    hour: "2-digit",
    minute: "2-digit",
    second: "2-digit",
  });
  return `Too many wrong PINs. Try again after ${until}.`;
}

/** What is wrong with a new PIN typed twice, or `null`. */
export function newPinProblem(pin: string, again: string): string | null {
  if (!/^\d{4,8}$/.test(pin)) return "A PIN is 4 to 8 digits.";
  if (pin !== again) return "The two PINs differ.";
  return null;
}
