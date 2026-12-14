import type { Track } from "@/api/types";

// Capture the queue before the naming dialog opens. Keep the first occurrence.
export function playlistEntries(queue: readonly Track[]): [string, string][] {
  const albums = new Map<string, string>();
  for (const { id, album_id } of queue) {
    if (id && !id.startsWith('local:') && !albums.has(id)) albums.set(id, album_id || id);
  }
  return Array.from(albums);
}

export type PendingChange = { kind: number; title: string } & (
  | { type: "move"; before: string[]; from: number; to: number }
  | { type: "queue"; tracks: [string, string][] }
);

export function reconcile(change: PendingChange, ids: string[]) {
  const before = change.type === "move" ? change.before : [];
  const after = change.type === "move" ? [...before] : change.tracks.map(([id]) => id);
  if (change.type === "move") after.splice(change.to, 0, ...after.splice(change.from, 1));
  const matches = (list: string[]) => ids.length === list.length && ids.every((id, i) => list[i] === id);
  return matches(after) ? "done" : matches(before) ? "retry" : "conflict";
}
