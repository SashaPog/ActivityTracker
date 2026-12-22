import {
  createContext,
  useContext,
  useEffect,
  useMemo,
  useState,
  type ReactNode,
} from "react";
import { modulesGet, type ModuleInfo } from "../api";

interface ModulesState {
  modules: ModuleInfo[];
  /** The Modules page hands the rows a switch returns, so every screen follows at once. */
  setModules: (m: ModuleInfo[]) => void;
}

const ModulesContext = createContext<ModulesState>({
  modules: [],
  setModules: () => undefined,
});

/** Loads the rows of the Modules page once for the whole window. */
export function ModulesProvider({ children }: { children: ReactNode }) {
  const [modules, setModules] = useState<ModuleInfo[]>([]);
  useEffect(() => {
    // Rows that fail to load leave everything on: no part is lost.
    modulesGet().then(setModules, () => undefined);
  }, []);
  const value = useMemo(() => ({ modules, setModules }), [modules]);
  return <ModulesContext value={value}>{children}</ModulesContext>;
}

export function useModules(): ModulesState {
  return useContext(ModulesContext);
}
