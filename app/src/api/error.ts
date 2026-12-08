import { invoke, type InvokeArgs } from "@tauri-apps/api/core";

/** `code` of a command error (SPEC §9.9); `unknown` for anything unexpected. */
export type ErrorCode = "invalid_argument" | "db" | "internal" | "unknown";

const KNOWN_CODES: readonly string[] = ["invalid_argument", "db", "internal"];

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
