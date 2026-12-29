export interface Box {
  x: number;
  y: number;
  width: number;
  height: number;
}

export interface Note {
  id: number;
  text: string;
  /** Which screen, window and heading it was made on. */
  where: string;
  box: Box;
  page: { width: number; height: number; url: string };
  /** What stood under the rectangle. */
  under: string[];
}

export async function loadNotes(): Promise<Note[]> {
  const answer = await fetch("/__notes");
  return (await answer.json()) as Note[];
}

export async function saveNote(note: Omit<Note, "id">): Promise<Note[]> {
  const answer = await fetch("/__notes", {
    method: "POST",
    body: JSON.stringify(note),
  });
  return (await answer.json()) as Note[];
}

export async function removeNote(id: number): Promise<Note[]> {
  const answer = await fetch(`/__notes?id=${String(id)}`, { method: "DELETE" });
  return (await answer.json()) as Note[];
}
