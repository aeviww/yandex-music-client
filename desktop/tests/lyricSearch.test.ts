import { expect, test } from "bun:test";
import { highlightLine, matchRecording, resolveLines, validLine, type LineResult } from "../src/lib/lyricSearch";
import type { Track } from "../src/api/types";

function hit(): LineResult {
  return {
    title: "Зелёный свет", artist: "Группа", duration_ms: 180000, source: "NetEase",
    fragment: "между крышами и небом", track: null, status: "loading",
  };
}

function track(id: string, duration_ms: number): Track {
  return { id, title: "ЗЕЛЕНЫЙ СВЕТ!", artists: [{ id: "1", name: "Группа" }],
    album_id: null, album_title: null, cover_url: null, duration_ms, available: true };
}

test("line search rejects empty, one-word and overlong phrases", () => {
  expect(validLine("  ... ")).toBe(false);
  expect(validLine("небо!")).toBe(false);
  expect(validLine("два слова")).toBe(true);
  expect(validLine("два " + "а".repeat(160))).toBe(false);
});

test("matching compares title, artist and duration, skipping unavailable recordings", () => {
  const song = track("1", 180000);
  const close = track("2", 181000);
  expect(matchRecording(hit(), [
    { ...song, available: false }, { ...song, title: "Другой трек" },
    { ...song, artists: [{ id: "2", name: "Другая группа" }] }, track("3", 220000),
  ])).toBeNull();
  expect(matchRecording(hit(), [track("4", 190000), close])).toEqual(close);
  expect(matchRecording({ ...hit(), artist: "Группа & Гость" }, [song])).toEqual(song);
});

test("one catalog error leaves other matches playable", async () => {
  const rows = [hit(), hit(), hit()];
  let calls = 0;
  await resolveLines(rows, async () => {
    if (++calls === 1) throw new Error("offline");
    return { tracks: [track(String(calls), 180000)] };
  }, () => true);
  expect(rows.map(row => row.status)).toEqual(["error", "ready", "ready"]);
  expect(rows[1].track?.id).toBe("2");
});

test("a superseded search cannot update rows or start more lookups", async () => {
  const rows = [hit(), hit(), hit()];
  let active = true;
  let calls = 0;
  await resolveLines(rows, async () => {
    calls++;
    active = false;
    return { tracks: [track("1", 180000)] };
  }, () => active);
  expect(calls).toBe(1);
  expect(rows.every(row => row.track === null)).toBe(true);
});

test("highlights the actual text without rendering external markup", () => {
  expect(highlightLine("… а Зелёный свет горит …", "зеленый, свет")).toEqual({
    before: "… а ", match: "Зелёный свет", after: " горит …",
  });
  const result = matchRecording({ ...hit(), title: "Left Hand" }, [{ ...track("7", 180000), title: "Left Foot" }]);
  expect(result).toBeNull();
});
