// @ts-check
// The flavour this copy of the extension talks to (SPEC §7.1). This file is
// the prod one; `pnpm ext:dev` writes the dev copy with the dev host name.

/** Native Messaging host name. */
export const HOST_NAME = "com.activitytracker.host";
/** "prod" or "dev". */
export const FLAVOUR = "prod";
