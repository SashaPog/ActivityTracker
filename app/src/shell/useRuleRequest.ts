import {
  createContext,
  useCallback,
  useContext,
  useEffect,
  useState,
} from "react";
import { onRuleRequest, privacyTakeRequest, type RuleRequest } from "../api";

/** A rule window that waits to be shown. */
export interface Waiting {
  request: RuleRequest | null;
  /** The screen has opened it. */
  done: () => void;
}

export const RuleRequestContext = createContext<Waiting>({
  request: null,
  done: () => undefined,
});

export const useWaitingRule = () => useContext(RuleRequestContext);

/**
 * Takes what "Hide this site" asked for, at start and on each new request;
 * `onArrive` brings the screen that shows it forward.
 */
export function useRuleRequest(onArrive: () => void): Waiting {
  const [request, setRequest] = useState<RuleRequest | null>(null);
  useEffect(() => {
    let cancelled = false;
    const take = () => {
      privacyTakeRequest().then(
        (found) => {
          if (cancelled || found === null) return;
          setRequest(found);
          onArrive();
        },
        () => undefined,
      );
    };
    take();
    const listening = onRuleRequest(take);
    // Without a Tauri window (tests) there are no events.
    listening.catch(() => undefined);
    return () => {
      cancelled = true;
      listening.then(
        (stop) => {
          stop();
        },
        () => undefined,
      );
    };
  }, [onArrive]);
  const done = useCallback(() => {
    setRequest(null);
  }, []);
  return { request, done };
}
