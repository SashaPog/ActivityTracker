// @vitest-environment jsdom
import { cleanup, fireEvent, render, screen } from "@testing-library/react";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import type { CategoriesPage } from "../../api";
import { CategoriesScreen } from "./CategoriesScreen";

const mocks = vi.hoisted(() => ({
  categoriesGet: vi.fn(),
  categoriesChange: vi.fn(),
  categoriesPreview: vi.fn(),
  categoriesLevels: vi.fn(),
  categoriesSearch: vi.fn(),
  categoriesTest: vi.fn(),
  categoriesUncategorized: vi.fn(),
}));
vi.mock("../../api", async (importActual) => ({
  ...(await importActual<typeof import("../../api")>()),
  ...mocks,
}));

const page: CategoriesPage = {
  categories: [
    {
      id: 1,
      parent: null,
      name: "Work",
      color: "#000001",
      productivity: 1,
    },
    {
      id: 2,
      parent: 1,
      name: "Programming",
      color: "#000002",
      productivity: 0,
    },
  ],
  rules: [],
  levels: ["Focus work", "Other work", "Neutral", "Personal", "Distracting"],
  undo: null,
  aliases: [],
  conflicts: [],
};

beforeEach(() => {
  mocks.categoriesGet.mockResolvedValue(page);
  mocks.categoriesUncategorized.mockResolvedValue([]);
  mocks.categoriesChange.mockResolvedValue(undefined);
  mocks.categoriesLevels.mockResolvedValue(undefined);
  mocks.categoriesPreview.mockResolvedValue({
    moves: [
      {
        from: { category: 2, level: 0 },
        to: { category: 1, level: 1 },
        ms: 7_200_000,
      },
    ],
    activities: 4,
    covers_ms: 0,
  });
});
afterEach(() => {
  cleanup();
  vi.clearAllMocks();
});

const openEdit = async () => {
  fireEvent.click(await screen.findByText("Edit categories and rules"));
};
const openTree = async () => {
  await openEdit();
  fireEvent.click(await screen.findByText("Tree", { selector: "button" }));
};

describe("CategoriesScreen", () => {
  it("asks where the time goes and shows what moves before deleting", async () => {
    render(<CategoriesScreen />);
    await openTree();
    fireEvent.click(await screen.findByLabelText("Programming options"));
    fireEvent.click(screen.getByText("Delete…"));
    expect(mocks.categoriesChange).not.toHaveBeenCalled();
    await screen.findByText(/Programming \(Focus work\) → Work/);
    fireEvent.click(screen.getByText("Delete", { selector: "[type=submit]" }));
    expect(mocks.categoriesChange).toHaveBeenCalledWith({
      kind: "delete_category",
      id: 2,
      to: 1,
    });
  });

  it("adds a category inside another, and renames a level", async () => {
    render(<CategoriesScreen />);
    await openTree();
    fireEvent.click(await screen.findByLabelText("Work options"));
    fireEvent.click(screen.getByText("Add inside"));
    fireEvent.change(screen.getByLabelText("Name"), {
      target: { value: "Writing" },
    });
    fireEvent.click(screen.getByText("Save"));
    expect(mocks.categoriesChange).toHaveBeenCalledWith({
      kind: "add_category",
      parent: 1,
      name: "Writing",
      color: "#000001",
      productivity: 1,
    });
    const level = screen.getByLabelText("Name of level 3");
    fireEvent.change(level, { target: { value: "So-so" } });
    fireEvent.blur(level);
    expect(mocks.categoriesLevels).toHaveBeenCalledWith([
      "Focus work",
      "Other work",
      "So-so",
      "Personal",
      "Distracting",
    ]);
  });

  it("shows the winner of a test and the other matches", async () => {
    const rule = {
      rank: 0,
      title_contains: null,
      category: 2,
      productivity: null,
      enabled: true,
    };
    mocks.categoriesGet.mockResolvedValue({
      ...page,
      rules: [
        { ...rule, id: 1, match_type: "app", pattern: "code.exe" },
        { ...rule, id: 2, match_type: "title", pattern: "docs" },
      ],
    });
    mocks.categoriesTest.mockResolvedValue({
      category: 2,
      productivity: 0,
      winner: 2,
      others: [1],
    });
    render(<CategoriesScreen />);
    await openEdit();
    fireEvent.click(await screen.findByText("Rules", { selector: "button" }));
    fireEvent.change(screen.getByRole("searchbox", { name: "Test a rule" }), {
      target: { value: "docs" },
    });
    await screen.findByText("Programming · Focus work");
    screen.getByText("Also matches:");
  });

  it("fills a new rule from the history and shows what it moves", async () => {
    mocks.categoriesSearch.mockResolvedValue([
      {
        kind: "site",
        category: null,
        name: "example.com",
        value: "example.com",
        ms: 60_000,
        rules: [],
        level_ms: [0, 0, 0, 0, 0],
        pages: [],
      },
    ]);
    render(<CategoriesScreen />);
    await openEdit();
    fireEvent.click(await screen.findByText("Rules", { selector: "button" }));
    fireEvent.click(screen.getByText("Add rule"));
    fireEvent.change(screen.getByLabelText("Find in your history"), {
      target: { value: "exa" },
    });
    fireEvent.click(await screen.findByText("example.com"));
    fireEvent.change(screen.getByLabelText("Category"), {
      target: { value: "1" },
    });
    await screen.findByLabelText("Preview");
    fireEvent.click(screen.getByText("Save"));
    expect(mocks.categoriesChange).toHaveBeenCalledWith({
      kind: "save_rule",
      rule: expect.objectContaining({
        match_type: "domain",
        pattern: "example.com",
        category: 1,
      }) as unknown,
    });
  });

  it("assigns the checked entries, each by a rule", async () => {
    const entry = {
      category: null,
      ms: 60_000,
      rules: [],
      level_ms: [0, 0, 0, 0, 0],
      pages: [],
      game: false,
    };
    mocks.categoriesUncategorized.mockResolvedValue([
      { ...entry, kind: "site", name: "example.com", value: "example.com" },
      { ...entry, kind: "app", name: "Editor", value: "editor.exe" },
    ]);
    render(<CategoriesScreen />);
    await openEdit();
    fireEvent.click(
      await screen.findByText("Uncategorized", { selector: "button" }),
    );
    fireEvent.click(await screen.findByLabelText("Select example.com"));
    fireEvent.click(screen.getByLabelText("Select Editor"));
    fireEvent.change(screen.getByLabelText("Category"), {
      target: { value: "1" },
    });
    fireEvent.click(screen.getByText("Assign selected"));
    screen.getByText("Make 2 rules?");
    fireEvent.click(screen.getByText("Save", { selector: "[type=submit]" }));
    const made = mocks.categoriesChange.mock.calls[0]?.[0] as {
      rules: { match_type: string; category: number }[];
    };
    expect(made.rules.map((r) => [r.match_type, r.category])).toEqual([
      ["domain", 1],
      ["app", 1],
    ]);
  });
});
