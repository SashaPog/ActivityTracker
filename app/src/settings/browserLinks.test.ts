import { describe, expect, it } from "vitest";
import type { BrowserLink } from "../api";
import { linkRows } from "./browserLinks";

const NOW = 1_000_000;

function link(p: Partial<BrowserLink>): BrowserLink {
  return {
    id: "chrome",
    name: "Google Chrome",
    state: "not_connected",
    ext_version: null,
    last_message_ms: null,
    host_registered: true,
    ...p,
  };
}

describe("linkRows", () => {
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
