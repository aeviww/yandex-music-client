import { expect, test, mock, beforeEach } from "bun:test";
import { matchTracks } from "../src/lib/quickSearch";
import { playlistEntries, reconcile } from "../src/lib/queuePlaylist";
import { createPinia, setActivePinia } from "pinia";
import { lyricTime, seekTime, readDelay, saveDelay } from "../src/lib/lyricsTiming";

const people = mock(async () => [] as { id: number }[]);
const create = mock(async (title: string, isPublic: boolean) => ({ kind: 7, title, track_count: 0 }));
const insert = mock(async () => true);
const ask = mock(async (): Promise<string | null> => "Test");
const notify = mock(() => {});
mock.module("@/api/client", () => ({ api: { geniusSearchPeople: people, playlistCreate: create, playlistAddTracks: insert } }));
mock.module("@/lib/dialogs", () => ({ askText: ask }));

mock.module("quasar", () => ({ Notify: { create: notify } }));
const { useLibraryStore } = await import("../src/stores/library");

beforeEach(() => {
  setActivePinia(createPinia());
  mock.clearAllMocks();
});

const track = (id: string, album_id: string | null = null) => ({
  id, album_id, title: id, artists: [], album_title: null,
  cover_url: null, duration_ms: null, available: true,
});

test("private playlist freezes order, drops repeats and prevents double submission", async () => {
  const store = useLibraryStore();
  const queue = [track("3", "4"), track("1"), track("3")];
  const pending = store.saveQueue(queue);
  queue.reverse();
  queue.push(track("7"));
  await store.saveQueue(queue);
  await pending;
  expect(create).toHaveBeenCalledTimes(1);
  expect(create).toHaveBeenCalledWith("Test", false);
  expect(insert).toHaveBeenCalledWith(7, [["3", "4"], ["1", "1"]]);
  expect(store.membership[7]).toEqual(["3", "1"]);
  expect(store.playlists[0].track_count).toBe(2);
  expect(store.savingQueue).toBe(false);
});

test("empty queue and cancelled dialog make no requests", async () => {
  const store = useLibraryStore();
  await store.saveQueue([]);
  expect(ask).not.toHaveBeenCalled();
  ask.mockResolvedValueOnce(null);
  await store.saveQueue([track("8")]);
  expect(create).not.toHaveBeenCalled();
  expect(store.savingQueue).toBe(false);
});

test("failed insert keeps the created playlist without claiming membership", async () => {
  const store = useLibraryStore();
  insert.mockRejectedValueOnce(new Error("offline"));
  await store.saveQueue([track("8")]);
  expect(store.playlists[0].track_count).toBe(0);
  expect(store.membership[7]).toBeUndefined();
  expect(store.savingQueue).toBe(false);
  expect(notify).toHaveBeenCalledWith(expect.objectContaining({ type: "negative" }));
});

test("karaoke and line clicks use inverse offsets", () => {
  expect(lyricTime(2, 500)).toBe(1500);
  for (const delay of [-500, 0, 500]) {
    expect(seekTime(lyricTime(2, delay), delay)).toBe(2);
  }
  expect(seekTime(200, -500)).toBe(0);
});

test("timing is per song, resettable and bounded", () => {
  const data = new Map<string, string>();
  const old = Object.getOwnPropertyDescriptor(globalThis, "localStorage");
  Object.defineProperty(globalThis, "localStorage", { configurable: true, value: {
    getItem: (k: string) => data.get(k) ?? null,
    setItem: (k: string, v: string) => data.set(k, v),
    removeItem: (k: string) => data.delete(k),
  } });
  try {
    saveDelay("a", -200);
    expect(readDelay("a")).toBe(-200);
    expect(readDelay("b")).toBe(0);
    saveDelay("a", 0);
    expect(data.size).toBe(0);
    saveDelay("b", 31000);
    expect(readDelay("b")).toBe(0);
  } finally {
    if (old) Object.defineProperty(globalThis, "localStorage", old);
    else Reflect.deleteProperty(globalThis, "localStorage");
  }
});

test("older Genius results cannot replace a newer search or song credits", async () => {
  const { useGeniusStore } = await import("../src/stores/genius");
  const genius = useGeniusStore();
  genius.enabled = true;
  genius.token = "test";
  let finish!: (value: { id: number }[]) => void;
  people.mockImplementationOnce(() => new Promise(resolve => { finish = resolve; }));
  const first = genius.searchPeople("first");
  people.mockResolvedValueOnce([{ id: 2 }]);
  await genius.searchPeople("second");
  finish([{ id: 1 }]);
  await first;
  expect(genius.people).toEqual([{ id: 2 }]);
  expect(genius.songCredits).toEqual([]);
});

test("recovery distinguishes applied, missing and conflicting operations", () => {
  const move = { type: "move" as const, kind: 1, title: "x", before: ["a","b","c"], from: 0, to: 2 };
  expect(reconcile(move, ["b","c","a"])).toBe("done");
  expect(reconcile(move, ["a","b","c"])).toBe("retry");
  expect(reconcile(move, ["b","c"])).toBe("conflict");
  const tracks = playlistEntries([track("local:abc"), track("9")]);
  expect(tracks).toEqual([["9","9"]]);
  const queue = { type: "queue" as const, title: "x", kind: 7, tracks };
  expect(reconcile(queue, [])).toBe("retry");
  expect(reconcile(queue, ["9"])).toBe("done");
  expect(reconcile(queue, ["1"])).toBe("conflict");
});

test("quick search matches artist and song across word order, ignores duplicates", () => {
  const song = { ...track("local:1"), title: "Зелёный", artists: [{ id: "", name: "Лес" }] };
  expect(matchTracks([song, song, track("other")], "лес ЗЕЛЕН")).toEqual([song]);
});
