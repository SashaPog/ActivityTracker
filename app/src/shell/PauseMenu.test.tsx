// @vitest-environment jsdom
import { cleanup, fireEvent, render, screen } from "@testing-library/react";
import { useState } from "react";
import { afterEach, describe, expect, it, vi } from "vitest";
import { PauseMenu } from "./PauseMenu";
import { MORE_PAUSES } from "./status";

afterEach(cleanup);

function Harness({ onPause }: { onPause: (m: number | null) => void }) {
  const [open, setOpen] = useState(false);
  return (
    <PauseMenu
      open={open}
      onToggle={() => {
        setOpen((o) => !o);
      }}
      onPause={(m) => {
        setOpen(false);
        onPause(m);
      }}
    />
  );
}

const items = () => screen.getAllByRole("menuitem");

describe("PauseMenu keyboard", () => {
  it("puts the focus on the first item when it opens", () => {
    render(<Harness onPause={vi.fn()} />);
    fireEvent.click(screen.getByLabelText("More pause lengths"));
    expect(document.activeElement).toBe(items()[0]);
  });

  it("moves with the arrows, wraps, and jumps with Home and End", () => {
    render(<Harness onPause={vi.fn()} />);
    fireEvent.click(screen.getByLabelText("More pause lengths"));
    const menu = screen.getByRole("menu");
    const last = MORE_PAUSES.length - 1;
    fireEvent.keyDown(menu, { key: "ArrowDown" });
    expect(document.activeElement).toBe(items()[1]);
    fireEvent.keyDown(menu, { key: "End" });
    expect(document.activeElement).toBe(items()[last]);
    fireEvent.keyDown(menu, { key: "ArrowDown" });
    expect(document.activeElement).toBe(items()[0]);
    fireEvent.keyDown(menu, { key: "ArrowUp" });
    expect(document.activeElement).toBe(items()[last]);
    fireEvent.keyDown(menu, { key: "Home" });
    expect(document.activeElement).toBe(items()[0]);
  });

  it("gives the focus back to the arrow button when an item is chosen", () => {
    const onPause = vi.fn();
    render(<Harness onPause={onPause} />);
    const more = screen.getByLabelText("More pause lengths");
    fireEvent.click(more);
    const first = items()[0];
    first.focus();
    fireEvent.click(first);
    expect(onPause).toHaveBeenCalledWith(MORE_PAUSES[0]?.minutes);
    expect(screen.queryByRole("menu")).toBeNull();
    expect(document.activeElement).toBe(more);
  });
});
