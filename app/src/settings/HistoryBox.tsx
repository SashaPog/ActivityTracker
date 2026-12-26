import { useState, type ReactNode } from "react";
import { useSave } from "./pageState";

/** A search in the recorded history; `children` lists what it found. */
export function HistoryBox<T>(props: {
  search: (text: string) => Promise<T[]>;
  children: (found: T[], clear: () => void) => ReactNode;
}) {
  const { search, children } = props;
  const [found, setFound] = useState<T[]>([]);
  const { error, save } = useSave();
  return (
    <div className="settings-field">
      <input
        type="search"
        className="control"
        placeholder="Find in your history"
        aria-label="Find in your history"
        onChange={(e) => {
          save(search(e.target.value), setFound);
        }}
      />
      {children(found, () => {
        setFound([]);
      })}
      {error && <p className="error">{error}</p>}
    </div>
  );
}
