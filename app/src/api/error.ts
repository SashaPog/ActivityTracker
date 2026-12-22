import { invoke, type InvokeArgs } from "@tauri-apps/api/core";

/** `code` of a command error (SPEC §9.9); `unknown` for anything unexpected. */
export type ErrorCode =
  "invalid_argument" | "module_off" | "db" | "internal" | "unknown";

const KNOWN_CODES: readonly string[] = [
  "invalid_argument",
  "module_off",
  "db",
  "internal",
];

/** The error every wrapper in `api/` rejects with. */
export class ApiError extends Error {
  readonly code: ErrorCode;

  constructor(code: ErrorCode, message: string) {
    super(message);
    this.name = "ApiError";
    this.code = code;
  }
}

/** Normalizes whatever `invoke` rejected with into an {@link ApiError}. */
export function toApiError(e: unknown): ApiError {
  if (e instanceof ApiError) return e;
  if (typeof e === "object" && e !== null && "message" in e) {
    const { code, message } = e as { code?: unknown; message: unknown };
    const known =
      typeof code === "string" && KNOWN_CODES.includes(code)
        ? (code as ErrorCode)
        : "unknown";
    return new ApiError(known, String(message));
  }
  return new ApiError("unknown", String(e));
}

/** Calls a command and rejects with an {@link ApiError} on failure. */
export async function call<T>(command: string, args?: InvokeArgs): Promise<T> {
  try {
    return await invoke<T>(command, args);
  } catch (e) {
    throw toApiError(e);
  }
}

let last: Promise<unknown> = Promise.resolve();

/**
 * Calls a command that changes something. The commands run on several
 * threads, so each change waits for the one before: the last one wins.
 */
export function change<T = undefined>(
  command: string,
  args?: InvokeArgs,
): Promise<T> {
  const done = last.then(() => call<T>(command, args));
  last = done.catch(() => undefined);
  return done;
}
