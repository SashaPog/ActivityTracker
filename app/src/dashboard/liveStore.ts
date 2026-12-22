import type { Live } from "../api";

/** Without live events for this long, the dashboard polls instead. */
const LIVE_STALE_MS = 5_000;

/** What the dashboard knows of the live time right now. */
export interface LiveState {
  /** The latest `live` event; `null` before the first one and once none came for {@link LIVE_STALE_MS}. */
  live: Live | null;
  /** How often the cards were told to query again without live events. */
  polls: number;
}

/**
 * The latest live event, outside React: every card reads what it needs from
 * it and is drawn again only when that part changed (`useLiveSelect`).
 */
export interface LiveStore {
  get: () => LiveState;
  subscribe: (listener: () => void) => () => void;
  /** An event came (or `liveNow` answered). */
  receive: (live: Live) => void;
  /** Run every {@link LIVE_STALE_MS}: forgets a snapshot nothing renews. */
  expire: () => void;
  /** Run every poll period: asks the cards to query again, if no events come. */
  poll: () => void;
}

export function createLiveStore(now: () => number = Date.now): LiveStore {
  let state: LiveState = { live: null, polls: 0 };
  let lastAt = Number.NEGATIVE_INFINITY;
  const listeners = new Set<() => void>();
  const set = (next: LiveState) => {
    state = next;
    for (const l of [...listeners]) l();
  };
  const stale = () => now() - lastAt > LIVE_STALE_MS;
  return {
    get: () => state,
    subscribe: (listener) => {
      listeners.add(listener);
      return () => {
        listeners.delete(listener);
      };
    },
    receive: (live) => {
      lastAt = now();
      set({ ...state, live });
    },
    expire: () => {
      if (stale() && state.live !== null) set({ ...state, live: null });
    },
    poll: () => {
      if (stale()) set({ ...state, polls: state.polls + 1 });
    },
  };
}
