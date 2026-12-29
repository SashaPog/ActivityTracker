import { last } from "../data/list";
import { useCallback, useEffect, useState } from "react";
import { createPortal } from "react-dom";
import "./marker.css";
import { loadNotes, removeNote, saveNote, type Note } from "./notes";
import { NoteForm, NoteList } from "./parts";
import { useMarking, type Draft } from "./useMarking";

/** An open modal window makes the rest of the page dead: go inside it. */
function useTopLayer() {
  const [host, setHost] = useState<Element>(document.body);
  useEffect(() => {
    const find = () => {
      setHost(
        last([...document.querySelectorAll("dialog[open]")]) ?? document.body,
      );
    };
    const watch = new MutationObserver(find);
    watch.observe(document.body, {
      subtree: true,
      childList: true,
      attributes: true,
      attributeFilter: ["open"],
    });
    return () => {
      watch.disconnect();
    };
  }, []);
  return host;
}

function useHotkey(toggle: () => void) {
  useEffect(() => {
    const onKey = (e: KeyboardEvent) => {
      if (e.altKey && e.code === "KeyM") {
        e.preventDefault();
        toggle();
      }
    };
    window.addEventListener("keydown", onKey, true);
    return () => {
      window.removeEventListener("keydown", onKey, true);
    };
  }, [toggle]);
}

/** Mark an area of the design and say what to change there. */
export function Marker() {
  const [on, setOn] = useState(false);
  const [listed, setListed] = useState(false);
  const [draft, setDraft] = useState<Draft | null>(null);
  const [notes, setNotes] = useState<Note[]>([]);
  useEffect(() => {
    void loadNotes().then(setNotes);
  }, []);
  const toggle = useCallback(() => {
    setOn((v) => !v);
  }, []);
  useHotkey(toggle);
  const done = useCallback((d: Draft) => {
    setDraft(d);
    setOn(false);
  }, []);
  const box = useMarking(on, done);
  const shown = box ?? draft?.box;
  const host = useTopLayer();
  return createPortal(
    <div data-marker className="marker">
      {on && <div className="marker-hint">Drag over what to change</div>}
      {shown && (
        <div
          className="marker-box"
          style={{
            left: shown.x,
            top: shown.y,
            width: shown.width,
            height: shown.height,
          }}
        />
      )}
      {draft && (
        <NoteForm
          onCancel={() => {
            setDraft(null);
          }}
          onSave={(text) => {
            void saveNote({ ...draft, text }).then(setNotes);
            setDraft(null);
          }}
        />
      )}
      {listed && (
        <NoteList
          notes={notes}
          onRemove={(id) => void removeNote(id).then(setNotes)}
        />
      )}
      <div className="marker-bar">
        <button type="button" aria-pressed={on} onClick={toggle}>
          Mark (Alt+M)
        </button>
        <button
          type="button"
          aria-pressed={listed}
          onClick={() => {
            setListed((v) => !v);
          }}
        >
          Notes: {notes.length}
        </button>
      </div>
    </div>,
    host,
  );
}
