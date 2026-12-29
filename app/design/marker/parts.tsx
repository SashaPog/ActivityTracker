import { useState } from "react";
import type { Note } from "./notes";

export function NoteForm(p: {
  onSave: (text: string) => void;
  onCancel: () => void;
}) {
  const [text, setText] = useState("");
  return (
    <form
      className="marker-panel"
      onSubmit={(e) => {
        e.preventDefault();
        if (text.trim()) p.onSave(text.trim());
      }}
    >
      <label>
        What to change here?
        <textarea
          autoFocus
          rows={4}
          value={text}
          onChange={(e) => {
            setText(e.target.value);
          }}
        />
      </label>
      <div className="marker-row">
        <button type="button" onClick={p.onCancel}>
          Cancel
        </button>
        <button type="submit">Save</button>
      </div>
    </form>
  );
}

export function NoteList(p: { notes: Note[]; onRemove: (id: number) => void }) {
  return (
    <ul className="marker-panel">
      {p.notes.length === 0 && <li>No notes yet.</li>}
      {p.notes.map((n) => (
        <li key={n.id}>
          <strong>
            {n.id}. {n.where}
          </strong>
          <span>{n.text}</span>
          <button
            type="button"
            onClick={() => {
              p.onRemove(n.id);
            }}
          >
            Remove
          </button>
        </li>
      ))}
    </ul>
  );
}
