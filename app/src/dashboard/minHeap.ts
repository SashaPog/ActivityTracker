/** A binary min-heap: `pop` gives the least item by `before`. */
export class MinHeap<T> {
  private readonly items: T[] = [];

  constructor(private readonly before: (a: T, b: T) => boolean) {}

  get size(): number {
    return this.items.length;
  }

  push(item: T): void {
    const a = this.items;
    a.push(item);
    let i = a.length - 1;
    while (i > 0) {
      const parent = (i - 1) >> 1;
      if (!this.before(item, a[parent])) break;
      a[i] = a[parent];
      i = parent;
    }
    a[i] = item;
  }

  pop(): T | undefined {
    const a = this.items;
    const top = a[0];
    const last = a.pop();
    if (last !== undefined && a.length > 0) this.sink(last);
    return top;
  }

  /** Puts `item` in the root's place and lets it sink to its own. */
  private sink(item: T): void {
    const a = this.items;
    let i = 0;
    for (;;) {
      let child = 2 * i + 1;
      if (child >= a.length) break;
      if (child + 1 < a.length && this.before(a[child + 1], a[child]))
        child += 1;
      if (!this.before(a[child], item)) break;
      a[i] = a[child];
      i = child;
    }
    a[i] = item;
  }
}
