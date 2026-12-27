import { describe, expect, it } from "vitest";
import type { AppInfo } from "../api";
import { filterApps, isCustomized, parseAfkSeconds } from "./appRules";

const app = (over: Partial<AppInfo>): AppInfo => ({
  id: 1,
  name: "Aion 2",
  exe_name: "aion2.exe",
  kind: "game",
  kind_manual: false,
  auto_kind: "game",
  threshold_s: null,
  signals: null,
  default_threshold_s: 60,
  default_signals: { sound: false, video: true, fullscreen: false, mic: true },
  ...over,
});

describe("parseAfkSeconds", () => {
  it("moves a number into 30–1800 whole seconds", () => {
    expect(parseAfkSeconds("30")).toBe(30);
    expect(parseAfkSeconds("3")).toBe(30);
    expect(parseAfkSeconds("90.4")).toBe(90);
    expect(parseAfkSeconds("9999")).toBe(1800);
  });

  it("is null for an empty or invalid field", () => {
    for (const v of ["", "  ", "abc"]) expect(parseAfkSeconds(v)).toBeNull();
  });
});

describe("isCustomized", () => {
  it("is true once the kind, threshold or signals were set", () => {
    expect(isCustomized(app({}))).toBe(false);
    expect(isCustomized(app({ kind_manual: true }))).toBe(true);
    expect(isCustomized(app({ threshold_s: 30 }))).toBe(true);
    expect(
      isCustomized(
        app({
          signals: {
            sound: false,
            video: false,
            fullscreen: false,
            mic: false,
          },
        }),
      ),
    ).toBe(true);
  });
});

describe("filterApps", () => {
  it("matches the name or the exe, ignoring case", () => {
    const apps = [app({}), app({ id: 2, name: "Code", exe_name: "code.exe" })];
    expect(filterApps(apps, " ")).toEqual(apps);
    expect(filterApps(apps, "AION").map((a) => a.id)).toEqual([1]);
    expect(filterApps(apps, "code.e").map((a) => a.id)).toEqual([2]);
  });
});
