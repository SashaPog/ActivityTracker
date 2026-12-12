import { describe, expect, it } from "vitest";
import {
  type Baseline,
  compare,
  type Entry,
  growth,
  invalid,
  shrink,
} from "./baseline.mjs";
import { valueOf } from "./linters.mjs";
import type { Finding } from "./repo.mjs";
import { LIMITS, rustSizes, syncCommands } from "./size.mjs";
import { selectorAt, styleRule } from "./styles.mjs";
import { unusedIn } from "./unused.mjs";
import { shapeOf } from "./ts-shape.mjs";

const entry = (name: string, value: number, file = "a.rs"): Entry => ({
  ...{ rule: "clippy::too_many_lines", file, name, value, audit: "S4" },
});
const finding = (name: string, value: number, file = "a.rs"): Finding => ({
  ...{ rule: "clippy::too_many_lines", file, name, value },
  ...{ line: 1, message: "" },
});
const baseline = (...entries: Entry[]): Baseline => ({
  rules: ["clippy::too_many_lines"],
  entries,
});

describe("compare", () => {
  it("allows what is listed and reports what is new or worse", () => {
    const entries = [entry("run", 100), entry("stop", 70)];
    const now = [finding("run", 100), finding("stop", 71), finding("new", 61)];
    const { broken, outdated } = compare(entries, now);
    expect(broken.map((f) => [f.name, f.was])).toEqual([
      ["stop", 70],
      ["new", undefined],
    ]);
    expect(outdated).toEqual([]);
  });

  it("asks to take fixed and improved ones off the list", () => {
    const entries = [entry("run", 100), entry("stop", 70)];
    const { broken, outdated } = compare(entries, [finding("run", 90)]);
    expect(broken).toEqual([]);
    expect(outdated.map((e) => e.name)).toEqual(["run", "stop"]);
  });

  it("adds up several places in one function", () => {
    const { broken } = compare(
      [entry("run", 1)],
      [finding("run", 1), finding("run", 1)],
    );
    expect(broken.map((f) => [f.was, f.value])).toEqual([[1, 2]]);
  });
});

describe("shrink", () => {
  it("removes, lowers and never adds or raises", () => {
    const entries = [entry("gone", 80), entry("less", 100), entry("more", 70)];
    const now = [finding("less", 90), finding("more", 75), finding("new", 61)];
    expect(shrink(entries, now)).toEqual([
      entry("less", 90),
      entry("more", 70),
    ]);
  });

  it("follows a function to another file, but not a longer one", () => {
    const now = [finding("B::run", 100, "b.rs"), finding("stop", 80, "b.rs")];
    expect(shrink([entry("A::run", 100), entry("stop", 70)], now)).toEqual([
      entry("B::run", 100, "b.rs"),
    ]);
  });
});

describe("the list itself", () => {
  const older = baseline(entry("run", 100), entry("stop", 70));

  it("may shrink, or name a moved function", () => {
    expect(growth(older, baseline(entry("run", 90, "b.rs")))).toEqual([]);
  });

  it("may not get a new entry or a higher number", () => {
    const more = baseline(...older.entries, entry("new", 1));
    expect(growth(older, more)).toHaveLength(1);
    const higher = baseline(entry("run", 101), entry("stop", 70));
    expect(growth(older, higher)).toHaveLength(1);
  });

  it("may bring the entries of a rule that is new", () => {
    const now = { rules: [...older.rules, "jscpd"], entries: older.entries };
    const copy = { ...entry("x", 9), rule: "jscpd" };
    expect(growth(older, { ...now, entries: [...now.entries, copy] })).toEqual(
      [],
    );
  });

  it("needs a listed rule and an audit ID", () => {
    const b = baseline({ ...entry("run", 1), audit: "" });
    expect(invalid(b)).toHaveLength(1);
    expect(invalid({ ...older, rules: [] })).toHaveLength(2);
    expect(invalid(older)).toEqual([]);
  });
});

it("reads how far a lint goes over its limit", () => {
  const messages: [string, number][] = [
    ["this function has too many lines (113/60)", 113],
    ["the function has a cognitive complexity of (16/10)", 16],
    ["Function 'a' has a complexity of 20. Maximum allowed is 10.", 20],
    [
      "Refactor this function to reduce its Cognitive Complexity from 29 to the 10 allowed.",
      29,
    ],
    ["Define a constant instead of duplicating this literal 5 times.", 5],
    ["this block is too nested", 1],
  ];
  for (const [message, value] of messages) expect(valueOf(message)).toBe(value);
});

it("names a style finding by its property and selector", () => {
  const text = 'Disallowed value "4px" for property "border-top-left-radius"';
  expect(styleRule(text)).toBe("stylelint/border-radius");
  const css = [".a,", ".b {", "  color: red;", "  font-size: 1px;", "}"];
  expect(selectorAt(css, 4)).toBe(".b");
  expect(selectorAt(css, 1)).toBe("(file)");
});

it("names an unused export by its kind and name", () => {
  const exports = [{ name: "a", line: 3 }];
  const found = unusedIn({ file: "src/x.ts", exports, types: [], files: [{}] });
  expect(found.map((f) => [f.rule, f.file, f.name, f.line])).toEqual([
    ["knip/exports", "app/src/x.ts", "a", 3],
    ["knip/files", "app/src/x.ts", "(file)", 1],
  ]);
});

describe("sizes", () => {
  const rustFile = {
    ...{ file: "core/src/a.rs", lines: 1, fns: [], structs: [] },
    sync_commands: [],
    impls: [{ name: "Big", line: 5, methods: 10, test: false }],
  };

  it("adds up the impl blocks of a type in one crate", () => {
    const other = { ...rustFile, file: "core/src/b.rs" };
    const elsewhere = { ...rustFile, file: "shell/src/b.rs" };
    expect(rustSizes([rustFile, elsewhere])).toEqual([]);
    expect(rustSizes([rustFile, other]).map((f) => f.value)).toEqual([20]);
  });

  it("reports commands that are not async", () => {
    const sync_commands = [{ name: "stats_top", line: 3 }];
    const found = syncCommands([rustFile, { ...rustFile, sync_commands }]);
    expect(found.map((f) => [f.rule, f.name])).toEqual([
      ["rust/async-command", "stats_top"],
    ]);
  });

  it("leaves test structs out", () => {
    const fields = LIMITS.structFields + 1;
    const structs = [
      { name: "A", line: 1, fields, test: false },
      { name: "B", line: 2, fields, test: true },
    ];
    const found = rustSizes([{ ...rustFile, impls: [], structs }]);
    expect(found.map((f) => f.name)).toEqual(["A"]);
  });

  it("counts props from the type, inline or by name", () => {
    const { components } = shapeOf(
      "a.tsx",
      `type Props = { a: 1; b: 2 } & { c: 3 };
interface More { a: 1 }
function One(p: Props) { return null; }
const Two = ({ x, y }: { x: 1; y?: 2 }) => null;
function Three({ a }: More) { return null; }
function Four({ a, b }: Imported) { return null; }
function helper(p: Props) { return null; }`,
    );
    expect(components.map((c) => [c.name, c.props])).toEqual([
      ["One", 3],
      ["Two", 2],
      ["Three", 1],
      ["Four", 2],
    ]);
  });
});
