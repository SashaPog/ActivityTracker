import { describe, expect, it } from "vitest";
import type { BrowserLink } from "../../api";
import { linkRows, outdatedExtensions } from "./browserLinks";

const NOW = 1_000_000;

function link(p: Partial<BrowserLink>): BrowserLink {
  return {
    id: "chrome",
    name: "Google Chrome",
    state: "not_connected",
    ext_version: null,
    last_message_ms: null,
    profiles: 0,
    incognito_allowed: null,
    host_registered: true,
    ...p,
  };
}

describe("linkRows", () => {
  it("shows profiles and Allow in Incognito (task 4.12)", () => {
    const [row] = linkRows(
      [
        link({
          state: "connected",
          ext_version: "0.4.1",
          last_message_ms: NOW,
          profiles: 2,
          incognito_allowed: false,
        }),
      ],
      NOW,
    );
    expect(row.detail.replace(/\u00a0/g, " ")).toBe(
      "last message 0 s ago · v0.4.1 · 2 profiles · Allow in Incognito off",
    );
  });

  it("describes each state", () => {
    const rows = linkRows(
      [
        link({
          state: "connected",
          ext_version: "0.4.0",
          last_message_ms: NOW - 2_000,
        }),
        link({ id: "edge", name: "Microsoft Edge" }),
        link({ id: "brave", name: "Brave", host_registered: false }),
        link({
          id: "opera",
          name: "Opera",
          state: "no_messages",
          last_message_ms: NOW - 180_000,
        }),
      ],
      NOW,
    );
    const plain = (t: string) => t.replace(/\u00a0/g, " ");
    expect(rows.map((r) => [r.stateLabel, plain(r.detail)])).toEqual([
      ["Connected", "last message 2 s ago · v0.4.0"],
      ["Not connected", "host registered"],
      ["Not connected", "host not registered"],
      ["No messages", "connected, no messages for 3 min"],
    ]);
  });
});

describe("outdatedExtensions", () => {
  it("names the browsers that still run another version (task 5.9)", () => {
    const links = [
      link({ name: "Chrome", ext_version: "0.4.1" }),
      link({ name: "Edge", ext_version: "0.5.0" }),
      link({ name: "Brave" }),
    ];
    expect(outdatedExtensions(links, "0.5.0")).toEqual(["Chrome"]);
  });
});
