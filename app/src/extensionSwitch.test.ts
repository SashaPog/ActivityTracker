// What the app's module switches mean for the extension (task R.15.5).
import { describe, expect, it } from "vitest";
import { isVideoOff, viewOrOff } from "../../browser-extension/switch.js";
import videoScript from "../../browser-extension/video.js?raw";

describe("the Video switch", () => {
  it("is read from the status; an older app has none, so video stays on", () => {
    expect(isVideoOff({ tracking: true, video_off: true })).toBe(true);
    expect(isVideoOff({ tracking: true, video_off: false })).toBe(false);
    expect(isVideoOff({ tracking: true })).toBe(false);
    expect(isVideoOff(null)).toBe(false);
  });

  it("makes the page script stop on `video_stop`", () => {
    expect(videoScript).toContain('msg.t === "video_stop"');
  });
});

describe("the popup after the app said it is switched off", () => {
  const usual = () => ({ state: "down" as const });

  it("shows 'off', not 'not running'", () => {
    expect(viewOrOff({ off: true }, usual)).toEqual({ state: "off" });
  });

  it("shows the usual view when the app is not off, and for no reply", () => {
    expect(viewOrOff({ off: false }, usual)).toEqual({ state: "down" });
    expect(viewOrOff({ connected: true }, usual)).toEqual({ state: "down" });
    expect(viewOrOff(null, usual)).toEqual({ state: "down" });
  });
});
