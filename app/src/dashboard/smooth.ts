import type { StripBar } from "../api";
import { MinHeap } from "./minHeap";

/**
 * Display smoothing (task 3.5.2): gaps shorter than this between bars are
 * closed, so same-state bars join and sampler hiccups do not show as dark
 * slivers. A future Settings task makes it configurable (P.3).
 */
const DISPLAY_MERGE_GAP_MS = 60_000;
/** Bars shorter than this are absorbed into a touching neighbour. */
const DISPLAY_MIN_BAR_MS = 60_000;

const length = (b: StripBar) => b.end_ms - b.start_ms;

/** A bar in a list of its neighbours; `stamp` moves when it changes. */
interface Node {
  bar: StripBar;
  /** Place in the first list: the order of the bars, kept by every merge. */
  seq: number;
  prev: Node | null;
  next: Node | null;
  alive: boolean;
  stamp: number;
}

/** A bar that may be absorbed, as it was when it was put in the queue. */
interface Candidate {
  node: Node;
  stamp: number;
  length: number;
}

/** The shortest first; of equal ones, the earliest. */
const shorter = (a: Candidate, b: Candidate) =>
  a.length < b.length || (a.length === b.length && a.node.seq < b.node.seq);

/** Copies in time order, with each gap under `gapMs` closed by stretching the earlier bar. */
function closeGaps(bars: readonly StripBar[], gapMs: number): StripBar[] {
  const closed = bars
    .filter((b) => b.end_ms > b.start_ms)
    .sort((a, b) => a.start_ms - b.start_ms)
    .map((b) => ({ ...b }));
  closed.forEach((cur, i) => {
    const next = closed[i + 1] as StripBar | undefined;
    if (
      next &&
      next.start_ms > cur.end_ms &&
      next.start_ms - cur.end_ms < gapMs
    )
      cur.end_ms = next.start_ms;
  });
  return closed;
}

/** Joins touching bars of the same state (input in time order). */
function mergeSame(bars: StripBar[]): StripBar[] {
  const out: StripBar[] = [];
  for (const b of bars) {
    const last = out[out.length - 1] as StripBar | undefined;
    if (last && last.state === b.state && b.start_ms <= last.end_ms) {
      last.end_ms = Math.max(last.end_ms, b.end_ms);
    } else {
      out.push({ ...b });
    }
  }
  return out;
}

function link(bars: StripBar[]): Node[] {
  const nodes = bars.map((bar, seq) => ({
    bar,
    seq,
    prev: null as Node | null,
    next: null as Node | null,
    alive: true,
    stamp: 0,
  }));
  nodes.forEach((n, i) => {
    n.prev = nodes[i - 1] ?? null;
    n.next = nodes[i + 1] ?? null;
  });
  return nodes;
}

/** The neighbour if it touches `edge` and is not a live pending bar. */
const touching = (x: Node | null, edge: "end" | "start", at: number) =>
  x !== null &&
  x.bar.state !== "pending" &&
  (edge === "end" ? x.bar.end_ms : x.bar.start_ms) === at
    ? x
    : null;

/** The bars `n` could be absorbed by, or `null` if it may not be absorbed. */
function absorbers(n: Node, minMs: number) {
  if (length(n.bar) >= minMs || n.bar.state === "pending") return null;
  const prev = touching(n.prev, "end", n.bar.start_ms);
  const next = touching(n.next, "start", n.bar.end_ms);
  return prev || next ? { prev, next } : null;
}

function drop(n: Node): void {
  n.alive = false;
  if (n.prev) n.prev.next = n.next;
  if (n.next) n.next.prev = n.prev;
}

/**
 * Joins `n` with the touching bars of its state next to it, in both
 * directions; returns the bar that is left.
 */
function joinSame(n: Node): Node {
  let cur = n;
  const same = (a: Node, b: Node) =>
    a.bar.state === b.bar.state && b.bar.start_ms <= a.bar.end_ms;
  while (cur.next && same(cur, cur.next)) {
    cur.bar.end_ms = Math.max(cur.bar.end_ms, cur.next.bar.end_ms);
    drop(cur.next);
  }
  while (cur.prev && same(cur.prev, cur)) {
    const prev = cur.prev;
    prev.bar.end_ms = Math.max(prev.bar.end_ms, cur.bar.end_ms);
    drop(cur);
    cur = prev;
  }
  return cur;
}

/**
 * Takes `node` out and gives its span to the longer of the bars that touch
 * it (the earlier one if they are as long); returns the bar that is left.
 */
function absorb(
  node: Node,
  { prev, next }: { prev: Node | null; next: Node | null },
): Node {
  drop(node);
  // One of them exists: `absorbers` found one.
  const target =
    prev && (!next || length(prev.bar) >= length(next.bar))
      ? prev
      : (next as Node);
  if (target === prev) target.bar.end_ms = node.bar.end_ms;
  else target.bar.start_ms = node.bar.start_ms;
  return joinSame(target);
}

/**
 * The bars to draw: a coarser copy of the exact bars (which stay as they are
 * for the tooltip). Gaps under `gapMs` are closed by stretching the earlier
 * bar; then, shortest first, each bar under `minMs` that touches a neighbour
 * is absorbed by its longer touching neighbour. A short bar with no
 * neighbour (alone between no-data stretches) is kept. Live pending bars
 * are never absorbed and absorb nothing, so a short pending tail shows.
 *
 * The bars are in a linked list and the short ones in a queue, so a bar
 * that is absorbed costs a few steps, not a walk over all (n log n in all).
 * `bars` must not overlap, as the strips of Rust never do.
 */
export function smoothBars(
  bars: readonly StripBar[],
  gapMs = DISPLAY_MERGE_GAP_MS,
  minMs = DISPLAY_MIN_BAR_MS,
): StripBar[] {
  const nodes = link(mergeSame(closeGaps(bars, gapMs)));
  const queue = new MinHeap<Candidate>(shorter);
  /** Queues `n` as it is now; what was queued of it before is out of date. */
  const offer = (n: Node | null) => {
    if (n === null || !n.alive) return;
    n.stamp += 1;
    if (absorbers(n, minMs))
      queue.push({ node: n, stamp: n.stamp, length: length(n.bar) });
  };
  nodes.forEach(offer);

  for (let c = queue.pop(); c; c = queue.pop()) {
    const { node } = c;
    const near = node.alive && node.stamp === c.stamp && absorbers(node, minMs);
    if (!near) continue;
    const around = [node.prev, node.next];
    const target = absorb(node, near);
    for (const n of [...around, target, target.prev, target.next]) offer(n);
  }
  return nodes.filter((n) => n.alive).map((n) => n.bar);
}
