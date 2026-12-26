// @vitest-environment jsdom
import { cleanup, render, screen } from "@testing-library/react";
import { afterEach, describe, expect, it, vi } from "vitest";
import { Nav } from "./Nav";

vi.mock("./StatusBox", () => ({ StatusBox: () => null }));

afterEach(cleanup);

describe("Nav", () => {
  it("lists the screens, with the later ones greyed out", () => {
    render(<Nav current="dashboard" onSelect={() => undefined} />);
    const buttons = screen.getAllByRole<HTMLButtonElement>("button");
    expect(buttons.map((b) => b.textContent)).toEqual([
      "Dashboard",
      "Timeline",
      "Reports",
      "Categories",
      "Privacy",
      "Settings",
    ]);
    expect(buttons.map((b) => b.disabled)).toEqual([
      false,
      false,
      true,
      false,
      false,
      false,
    ]);
    expect(buttons[0]?.getAttribute("aria-current")).toBe("page");
  });
});
