import {
  useCallback,
  useEffect,
  useState,
  type Dispatch,
  type SetStateAction,
} from "react";
import { toApiError } from "../api";
import { useLate } from "../shell/useLate";

/**
 * Saving, with its error: `save` clears the error, runs the change and
 * either hands the result to `onDone` or shows why it failed. No page has
 * its own code for this (task R.17.3).
 */
export function useSave() {
  const [error, setError] = useState<string | null>(null);
  const save = useCallback(
    <R>(task: Promise<R>, onDone?: (result: R) => void) => {
      setError(null);
      task.then(
        (result) => {
          onDone?.(result);
        },
        (e: unknown) => {
          setError(toApiError(e).message);
        },
      );
    },
    [],
  );
  return { error, save, setError };
}

interface Page<T> {
  /** `null` until loaded. */
  value: T | null;
  /** When it was loaded last (ms), to compare with times in the value. */
  loadedAt: number;
  setValue: Dispatch<SetStateAction<T | null>>;
  /** Why the last load or save failed. */
  error: string | null;
  save: <R>(task: Promise<R>, onDone?: (result: R) => void) => void;
  /** Loads again (after a change that came from elsewhere). */
  reload: () => void;
}

/**
 * What a Settings page needs: the value `load` gives (again every
 * `refreshMs` when asked to, and when `reloadOn` changes), saving, and the
 * error of either. `load` must
 * be the same function on each render (one from `api/`).
 */
export function usePage<T>(
  load: () => Promise<T>,
  options: { refreshMs?: number; reloadOn?: unknown } = {},
): Page<T> {
  const [value, setValue] = useState<T | null>(null);
  /** What loaded the value: another range has another `load`. */
  const [loadedBy, setLoadedBy] = useState<(() => Promise<T>) | null>(null);
  const [loadedAt, setLoadedAt] = useState(0);
  const { error, save, setError } = useSave();
  const [round, setRound] = useState(0);
  const { refreshMs, reloadOn } = options;

  useEffect(() => {
    let cancelled = false;
    const run = () => {
      load().then(
        (v) => {
          if (cancelled) return;
          setValue(v);
          setLoadedBy(() => load);
          setLoadedAt(Date.now());
          setError(null);
        },
        (e: unknown) => {
          if (!cancelled) setError(toApiError(e).message);
        },
      );
    };
    run();
    const id = refreshMs === undefined ? null : setInterval(run, refreshMs);
    return () => {
      cancelled = true;
      if (id !== null) clearInterval(id);
    };
  }, [load, refreshMs, reloadOn, round, setError]);

  const reload = useCallback(() => {
    setRound((n) => n + 1);
  }, []);
  const late = useLate(loadedBy !== null && loadedBy !== load ? load : null);
  return {
    value: late ? null : value,
    loadedAt,
    setValue,
    error,
    save,
    reload,
  };
}
