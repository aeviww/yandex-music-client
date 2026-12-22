import { expect, test } from "bun:test";
import { queueSnapshot, restoreQueue } from "../src/lib/queueSnapshot";
import type { Track } from "../src/api/types";

function track(id: string, available = true): Track {
  return {
    id, title: id, artists: [], available, album_id: "42",
    album_title: null, cover_url: null, duration_ms: 1000,
  };
}

test("local files never reach the remote queue or shift the selected track", () => {
  const list = [track("local:secret"), track("1"), track("2")];
  expect(queueSnapshot(list, 0)).toBeNull();
  expect(queueSnapshot(list, -1)).toBeNull();
  expect(queueSnapshot(list, 2)).toEqual({
    tracks: [{ id: "1", albumId: "42" }, { id: "2", albumId: "42" }],
    index: 1,
  });
});

test("remote ordering and repeated tracks survive unordered metadata", () => {
  const first = track("1");
  const second = track("2");
  expect(restoreQueue({
    ids: ["1", "2", "1"], index: 2, tracks: [second, first],
  })).toEqual({ tracks: [first, second, first], index: 2 });
});

test("skip missing and unavailable tracks and select the next playable item", () => {
  const last = track("4");
  expect(restoreQueue({
    ids: ["1", "2", "3", "4"], index: 2, tracks: [track("1"), track("3", false), last],
  })).toEqual({ tracks: [track("1"), last], index: 1 });
  expect(() => restoreQueue({ ids: ["1"], index: 0, tracks: [] })).toThrow();
});
