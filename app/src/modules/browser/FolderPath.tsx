import { useState } from "react";

/** A folder's path on a line of its own, with a button that copies it. */
export function FolderPath({ dir }: { dir: string }) {
  const [said, setSaid] = useState("");
  const copy = () => {
    navigator.clipboard.writeText(dir).then(
      () => {
        setSaid("Copied");
      },
      () => {
        setSaid("Not copied: select the path and press Ctrl+C");
      },
    );
  };
  return (
    <div className="folder-path">
      <code>{dir}</code>
      <button type="button" className="control" onClick={copy}>
        Copy path
      </button>
      <span className="settings-hint inline" role="status">
        {said}
      </span>
    </div>
  );
}
