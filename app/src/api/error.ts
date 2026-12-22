import { invoke } from "@tauri-apps/api/core";
import {
  ERROR_CODES,
  type Commands,
  type ErrorCode as RustErrorCode,
} from "./generated";

/** `code` of a command error (SPEC §9.9); `unknown` for anything unexpected. */
export type ErrorCode = RustErrorCode | "unknown";

const KNOWN_CODES: readonly string[] = ERROR_CODES;

/** The name of a command, as Rust has it (`Commands` is generated). */
type Command = keyof Commands;
type Args<K extends Command> = Commands[K]["args"];

/** The arguments of a command: none, or the object it takes. */
type ArgList<K extends Command> = Args<K> extends undefined ? [] : [Args<K>];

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
export async function call<K extends Command>(
  command: K,
  ...args: ArgList<K>
): Promise<Commands[K]["result"]> {
  try {
    return await invoke<Commands[K]["result"]>(command, args[0]);
  } catch (e) {
    throw toApiError(e);
  }
}

let last: Promise<unknown> = Promise.resolve();

/**
 * Calls a command that changes something. The commands run on several
 * threads, so each change waits for the one before: the last one wins.
 */
export function change<K extends Command>(
  command: K,
  ...args: ArgList<K>
): Promise<Commands[K]["result"]> {
  const done = last.then(() => call(command, ...args));
  last = done.catch(() => undefined);
  return done;
}
