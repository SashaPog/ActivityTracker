import {
  createContext,
  useCallback,
  useContext,
  useEffect,
  useRef,
  useState,
  useSyncExternalStore,
  type ReactNode,
} from "react";
import { liveNow, onLive } from "../api";
import { same } from "./same";
import { createLiveStore, type LiveState, type LiveStore } from "./liveStore";

/** The polling period without live events. */
const POLL_MS = 10_000;
/** How often a snapshot that nothing renews is forgotten. */
const EXPIRE_MS = 5_000;

const LiveContext = createContext<LiveStore>(createLiveStore());

/** The store of this dashboard. */
function useLiveStore(): LiveStore {
  return useContext(LiveContext);
}

/** Feeds the store from Tauri's `live` events, and keeps it fresh. */
function useFeed(store: LiveStore): void {
  useEffect(() => {
    const expire = setInterval(store.expire, EXPIRE_MS);
    const poll = setInterval(store.poll, POLL_MS);
    return () => {
      clearInterval(expire);
      clearInterval(poll);
    };
  }, [store]);

  useEffect(() => {
    let unlisten: (() => void) | undefined;
    let cancelled = false;
    // Opening the window or coming back to it shows the time not yet saved
    // at once, without waiting for the next event (task 4.10.1).
    const now = () => {
      liveNow().then(
        (l) => {
          if (!cancelled && l) store.receive(l);
        },
        () => undefined,
      );
    };
    const onVisible = () => {
      if (document.visibilityState === "visible") now();
    };
    now();
    window.addEventListener("focus", now);
    document.addEventListener("visibilitychange", onVisible);
    void onLive(store.receive).then(
      (u) => {
        if (cancelled) u();
        else unlisten = u;
      },
      () => {
        // No event bridge (not running in Tauri): polling only.
      },
    );
    return () => {
      cancelled = true;
      unlisten?.();
      window.removeEventListener("focus", now);
      document.removeEventListener("visibilitychange", onVisible);
    };
  }, [store]);
}

/** Gives the dashboard below it one live store, fed by the events. */
export function LiveProvider({ children }: { children: ReactNode }) {
  const [store] = useState(createLiveStore);
  useFeed(store);
  return <LiveContext value={store}>{children}</LiveContext>;
}

/**
 * `select`ed from the live state. The component is drawn again only when
 * the selected value is not `same` as before: a card that shows only its
 * own part does not follow the other parts' ticks. `select` must not change
 * between renders unless what it reads did (`useCallback`).
 */
export function useLiveSelect<T>(select: (state: LiveState) => T): T {
  const store = useLiveStore();
  const last = useRef<{ state: LiveState; select: typeof select; value: T }>(
    null,
  );
  const snapshot = useCallback((): T => {
    const state = store.get();
    const prev = last.current;
    if (prev && prev.state === state && prev.select === select)
      return prev.value;
    const picked = select(state);
    const value = prev && same(prev.value, picked) ? prev.value : picked;
    last.current = { state, select, value };
    return value;
  }, [store, select]);
  return useSyncExternalStore(store.subscribe, snapshot);
}
