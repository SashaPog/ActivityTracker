// @vitest-environment jsdom
import { cleanup, fireEvent, render, screen } from "@testing-library/react";
import { afterEach, describe, expect, it, vi } from "vitest";
import { Dialog } from "./Dialog";

afterEach(cleanup);

describe("Dialog", () => {
  it("closes on a click outside it, not on one inside", () => {
    const onClose = vi.fn();
    render(
      <Dialog title="List" onClose={onClose}>
        <p>Row</p>
      </Dialog>,
    );
    const click = (on: Element, x: number) => {
      fireEvent.mouseDown(on, { clientX: x, clientY: x });
      fireEvent.click(on, { clientX: x, clientY: x });
    };
    // jsdom lays nothing out: the box is the point 0, 0.
    click(screen.getByText("Row"), 50);
    click(screen.getByRole("dialog"), 0);
    expect(onClose).not.toHaveBeenCalled();
    click(screen.getByRole("dialog"), 50);
    expect(onClose).toHaveBeenCalledOnce();
  });
});
