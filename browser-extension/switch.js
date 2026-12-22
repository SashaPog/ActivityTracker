// @ts-check
// What the app's switches mean for the extension (task R.15.5): pure
// functions, no `chrome.*`.

/**
 * While the app is switched off the extension looks for it this often: the
 * host is not registered then, so a try costs nothing, and the owner who
 * switches it on again should not wait a minute.
 */
export const OFF_RETRY_MS = 3000;

/** The app switched the Video module off: the page script stops. */
export const VIDEO_STOP = "video_stop";

/**
 * Whether the app's status says the Video module is off. A status from an
 * older app has no such field: video stays on.
 * @param {unknown} status
 */
export function isVideoOff(status) {
  return (
    typeof status === "object" &&
    status !== null &&
    "video_off" in status &&
    status.video_off === true
  );
}

/**
 * What the popup shows. "off" after the app said it is switched off (the
 * Browser module): not a crash, so not "not running".
 * @template V
 * @param {object | null} reply the popup's reply from the service worker
 * @param {() => V} other the usual view
 * @returns {V | {state: "off"}}
 */
export function viewOrOff(reply, other) {
  const off = reply !== null && "off" in reply && reply.off === true;
  return off ? { state: "off" } : other();
}
