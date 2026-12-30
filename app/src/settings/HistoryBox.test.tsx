// @vitest-environment jsdom
import {
  act,
  cleanup,
  fireEvent,
  render,
  screen,
} from "@testing-library/react";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { HistoryBox } from "./HistoryBox";

beforeEach(() => {
  vi.useFakeTimers();
});
afterEach(() => {
  cleanup();
  vi.useRealTimers();
});

const type = (value: string) =>
  fireEvent.change(screen.getByLabelText("Find in your history"), {
    target: { value },
  });
const wait = (ms: number) => act(() => vi.advanceTimersByTimeAsync(ms));

describe("HistoryBox", () => {
  it("asks once the typing stops, and drops an answer to an older text", async () => {
    const answers = new Map<string, (found: string[]) => void>();
    const search = vi.fn(
      (text: string) =>
        new Promise<string[]>((resolve) => answers.set(text, resolve)),
    );
    render(
      <HistoryBox search={search}>
        {(found) => <p role="status">{found.join()}</p>}
      </HistoryBox>,
    );
    type("e");
    type("ex");
    await wait(300);
    expect(search.mock.calls).toEqual([["ex"]]);
    type("exa");
    await wait(300);
    answers.get("exa")?.(["example.com"]);
    answers.get("ex")?.(["older"]);
    await wait(0);
    expect(screen.getByRole("status").textContent).toBe("example.com");
    type("");
    expect(screen.getByRole("status").textContent).toBe("");
  });
});
