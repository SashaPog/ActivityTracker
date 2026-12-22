import { describe, expect, it } from "vitest";
import type { ModuleInfo } from "../api";
import { moduleNote } from "./moduleNote";

const row = (over: Partial<ModuleInfo>): ModuleInfo => ({
  key: "video",
  name: "Video",
  chosen: true,
  in_effect: true,
  blocked_by: null,
  ...over,
});

describe("moduleNote", () => {
  it("says nothing for a module that runs", () => {
    expect(moduleNote(row({}))).toBeNull();
  });

  it("says nothing for a module that was switched off by hand", () => {
    expect(moduleNote(row({ chosen: false, in_effect: false }))).toBeNull();
  });

  it("names the need of a module that is chosen but not running", () => {
    const note = moduleNote(row({ in_effect: false, blocked_by: "Browser" }));
    expect(note).toBe(
      "Off for now: it needs Browser. It comes back when Browser is on.",
    );
  });

  it("names the need of a module that is also switched off", () => {
    const note = moduleNote(
      row({ chosen: false, in_effect: false, blocked_by: "Sound" }),
    );
    expect(note).toBe("It needs Sound, which is off.");
  });
});
