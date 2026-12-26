// @vitest-environment jsdom
import { render } from "@testing-library/react";
import { describe, expect, it } from "vitest";
import { Bars } from "./Lane";

describe("Bars", () => {
  it("takes its color only from the bar, not from a class of its state", () => {
    const state = "active" as const;
    const bar = { start_ms: 0, end_ms: 5, color: "red", state };
    const { container } = render(
      <Bars bars={[bar]} span={{ lo: 0, hi: 10 }} />,
    );
    const drawn = container.querySelector("i");
    expect(drawn?.className).toBe("tl-bar");
    expect(drawn?.style.getPropertyValue("--bar")).toBe("red");
  });
});
