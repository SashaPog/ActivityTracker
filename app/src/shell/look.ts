import { useEffect } from "react";
import { settingsGet } from "../api";
import { followMotion, setMotion } from "./motion";
import { followTheme, setTheme } from "./theme";

/** Applies the stored theme and animations, and follows Windows in both. */
export function useLook() {
  useEffect(() => {
    settingsGet().then(
      (s) => {
        setMotion(s["ui.motion"]);
        setTheme(s["ui.theme"]);
      },
      () => undefined,
    );
    const stops = [followMotion(), followTheme()];
    return () => {
      for (const stop of stops) stop();
    };
  }, []);
}
