import { createContext, useContext, useEffect, useState } from "react";
import { pinStatus, settingsGet, settingsSet, type Block } from "../api";
import type { DetailLevel } from "../shell/TopBar";
import { useDetailGate } from "../shell/usePin";
import {
  nextLevel,
  shownLevel,
  storedLevels,
  type BlockLevelMap,
} from "./blockLevels";

/** One block's level and what can be done with it. */
export interface OwnLevel {
  level: DetailLevel;
  locked: boolean;
  /** What the dashboard's switch says. */
  global: DetailLevel;
  /** What the block is always shown as, if set. */
  pinned: DetailLevel | undefined;
  /** Only while the dashboard is in Compact. */
  expand?: () => void;
  pin: (level: DetailLevel | undefined) => void;
  unlock: () => void;
}

const Levels = createContext<((block: Block) => OwnLevel) | null>(null);
export const BlockLevelsProvider = Levels.Provider;

const PLAIN: OwnLevel = {
  level: "compact",
  locked: false,
  global: "compact",
  pinned: undefined,
  pin: () => undefined,
  unlock: () => undefined,
};

export function useBlockLevel(block: Block): OwnLevel {
  return useContext(Levels)?.(block) ?? PLAIN;
}

/** The stored levels; `allowed`: the PIN need not be asked. */
function useStored() {
  const [pinned, setPinned] = useState<BlockLevelMap>({});
  const [allowed, setAllowed] = useState(false);
  useEffect(() => {
    let cancelled = false;
    Promise.all([settingsGet(), pinStatus()]).then(
      ([settings, pin]) => {
        if (cancelled) return;
        setPinned(storedLevels({ ...settings["ui.block_levels"] }));
        setAllowed(!pin.detailed_requires_pin || pin.unlocked);
      },
      () => undefined,
    );
    return () => {
      cancelled = true;
    };
  }, []);
  return { pinned, setPinned, allowed, setAllowed };
}

/** What a click opened; forgotten when the switch moves. */
function useOpened(global: DetailLevel) {
  const [state, setState] = useState<{
    global: DetailLevel;
    levels: BlockLevelMap;
  }>({
    global,
    levels: {},
  });
  const opened = state.global === global ? state.levels : {};
  const open = (block: Block, level: DetailLevel | undefined) => {
    setState({ global, levels: { ...opened, [block]: level } });
  };
  return { opened, open };
}

/** The level of every block, under the dashboard's switch (SPEC §9.2). */
export function useBlockLevels(global: DetailLevel) {
  const { pinned, setPinned, allowed, setAllowed } = useStored();
  const { opened, open } = useOpened(global);
  const { gate, prompt } = useDetailGate();
  const through = (level: DetailLevel | undefined, then: () => void) => {
    if (level !== "detailed") then();
    else
      gate(() => {
        setAllowed(true);
        then();
      });
  };
  const pin = (block: Block, level: DetailLevel | undefined) => {
    through(level, () => {
      // No level: the entry is left out.
      const next = storedLevels({ ...pinned, [block]: level });
      setPinned(next);
      open(block, undefined);
      void settingsSet({ "ui.block_levels": next }).catch(() => undefined);
    });
  };
  const wanted = (block: Block) => opened[block] ?? pinned[block] ?? global;
  const levels = (block: Block): OwnLevel => {
    const shown = shownLevel(wanted(block), global, allowed);
    const step = () => {
      const next = nextLevel(shown.level);
      through(next, () => {
        open(block, next);
      });
    };
    return {
      ...shown,
      global,
      pinned: pinned[block],
      expand: global === "compact" ? step : undefined,
      pin: (level) => {
        pin(block, level);
      },
      unlock: () => {
        through("detailed", () => undefined);
      },
    };
  };
  const anyDetailed = (["browser", "apps", "games"] as const).some(
    (b) => shownLevel(wanted(b), global, allowed).level === "detailed",
  );
  return { levels, anyDetailed, prompt };
}
