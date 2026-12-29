import { expect, test } from "bun:test";
import { createPinia, setActivePinia } from "pinia";
import type { PlayEventV2, StatsTrackMeta, Track } from "../src/api/types";
import {
  buildArtistIdMap,
  buildSeries,
  computePeriodRange,
  computeStreaks,
  computeSummary,
  computeTopArtists,
  computeTopTracks,
  dayKey,
  isCountedPlay,
  migrateLegacyEvents,
  splitByLocalDay,
} from "../src/lib/statsAnalytics";
import { useStatsStore } from "../src/stores/stats";

const NOW = new Date(2026, 11, 18, 23, 0, 0).getTime(); // 2026-12-18 23:00 local

function mkEvent(
  sid: string,
  tid: string,
  y: number,
  m: number,
  d: number,
  sec: number,
  dur: number | null = 180_000,
  fin = false,
): PlayEventV2 {
  const at = new Date(y, m - 1, d, 14, 0, 0).getTime();
  const dk = dayKey(at);
  return {
    sid,
    tid,
    at,
    end: at + sec * 1000,
    sec,
    dur,
    src: "yandex",
    fin,
    days: { [dk]: sec },
  };
}

test("isCountedPlay uses 50% capped at 30s with 3s floor when duration is known", () => {
  expect(isCountedPlay(2, 4_000)).toBe(false);
  expect(isCountedPlay(3, 4_000)).toBe(true);
  expect(isCountedPlay(29, 60_000)).toBe(false);
  expect(isCountedPlay(30, 60_000)).toBe(true);
  expect(isCountedPlay(29, 300_000)).toBe(false);
  expect(isCountedPlay(30, 300_000)).toBe(true);
  expect(isCountedPlay(19, null)).toBe(false);
  expect(isCountedPlay(20, null)).toBe(true);
});

test("splitByLocalDay splits playback across midnight accurately", () => {
  const start = new Date(2026, 11, 17, 23, 58, 0).getTime();
  const end = new Date(2026, 11, 18, 0, 2, 0).getTime();
  const buckets = splitByLocalDay(start, end, 240);
  expect(buckets["2026-12-17"]).toBe(120);
  expect(buckets["2026-12-18"]).toBe(120);
});

test("year period builds 12-13 monthly buckets and computes active-day average instead of dividing by 365", () => {
  const events: PlayEventV2[] = [
    mkEvent("1", "t1", 2026, 12, 16, 6000),
    mkEvent("2", "t1", 2026, 12, 17, 12000),
    mkEvent("3", "t1", 2026, 12, 18, 6000),
  ];
  const tracks: Record<string, StatsTrackMeta> = {
    t1: {
      id: "t1",
      title: "Track 1",
      artists: [{ id: "a1", name: "Artist 1" }],
      albumId: "al1",
      albumTitle: "Album 1",
      cover: null,
      durationMs: 180_000,
    },
  };

  const range = computePeriodRange(events, "365d", NOW);
  const summary = computeSummary(events, tracks, range);
  expect(summary.activeDays).toBe(3);
  expect(summary.avgPerActiveDaySec).toBe(8000); // 24000 / 3, NOT 24000 / 365
  expect(summary.effectiveDays).toBe(3);

  const months = buildSeries(events, tracks, range, "month");
  expect(months.length).toBeGreaterThanOrEqual(12);
  const dec = months[months.length - 1]!;
  expect(dec.seconds).toBe(24000);
  expect(dec.plays).toBe(3);
});

test("computeTopArtists merges collaborations without fake combined strings", () => {
  const events: PlayEventV2[] = [
    mkEvent("1", "solo", 2026, 12, 18, 180),
    mkEvent("2", "feat", 2026, 12, 18, 120),
  ];
  const tracks: Record<string, StatsTrackMeta> = {
    solo: {
      id: "solo",
      title: "Solo",
      artists: [{ id: "a1", name: "Alpha" }],
      albumId: null,
      albumTitle: null,
      cover: null,
      durationMs: 180_000,
    },
    feat: {
      id: "feat",
      title: "Collab",
      artists: [
        { id: "a1", name: "Alpha" },
        { id: "a2", name: "Beta" },
      ],
      albumId: null,
      albumTitle: null,
      cover: null,
      durationMs: 120_000,
    },
  };

  const range = computePeriodRange(events, "7d", NOW);
  const withFeat = computeTopArtists(events, tracks, range, "time", 10, true);
  expect(withFeat.map((r) => [r.label, r.seconds, r.plays])).toEqual([
    ["Alpha", 300, 2],
    ["Beta", 120, 1],
  ]);

  const primaryOnly = computeTopArtists(events, tracks, range, "time", 10, false);
  expect(primaryOnly.map((r) => [r.label, r.seconds, r.plays])).toEqual([
    ["Alpha", 300, 2],
  ]);
});

test("computeTopTracks sorts full dataset by plays before slicing limit", () => {
  const events: PlayEventV2[] = [];
  const tracks: Record<string, StatsTrackMeta> = {};

  for (let i = 0; i < 12; i++) {
    const tid = `long-${i}`;
    tracks[tid] = {
      id: tid,
      title: `Long ${i}`,
      artists: [{ id: "a1", name: "A" }],
      albumId: null,
      albumTitle: null,
      cover: null,
      durationMs: 600_000,
    };
    events.push(mkEvent(`l-${i}`, tid, 2026, 12, 18, 600, 600_000));
  }

  // Short track has less total seconds (25 * 20 = 500s < 600s) but way more plays!
  tracks["short"] = {
    id: "short",
    title: "Short Hit",
    artists: [{ id: "a2", name: "B" }],
    albumId: null,
    albumTitle: null,
    cover: null,
    durationMs: 30_000,
  };
  for (let i = 0; i < 25; i++) {
    events.push(mkEvent(`s-${i}`, "short", 2026, 12, 18, 20, 30_000));
  }

  const range = computePeriodRange(events, "7d", NOW);
  const topByPlays = computeTopTracks(events, tracks, range, "plays", 5);
  expect(topByPlays[0]?.key).toBe("short");
  expect(topByPlays[0]?.plays).toBe(25);
});

test("migrateLegacyEvents preserves records and backfills artist ids across collaborations", () => {
  const migrated = migrateLegacyEvents([
    {
      id: "1",
      title: "Collab",
      artist: "Alpha, Beta",
      artistId: "id-alpha",
      cover: "https://example/1.jpg",
      at: new Date(2026, 11, 10, 12, 0, 0).getTime(),
      seconds: 150,
    },
    {
      id: "2",
      title: "Beta Solo",
      artist: "Beta",
      artistId: "id-beta",
      at: new Date(2026, 11, 10, 13, 0, 0).getTime(),
      seconds: 120,
    },
    {
      id: "3",
      title: "Zero",
      artist: "Nobody",
      at: new Date(2026, 11, 10, 14, 0, 0).getTime(),
      seconds: 0,
    },
  ]);

  expect(migrated.events.length).toBe(2); // zero-second junk dropped
  expect(migrated.tracks["1"]?.artists).toEqual([
    { id: "id-alpha", name: "Alpha" },
    { id: "id-beta", name: "Beta" },
  ]);
});

test("computeStreaks tracks current and best active day streaks", () => {
  const events: PlayEventV2[] = [
    mkEvent("1", "t1", 2026, 12, 10, 120),
    mkEvent("2", "t1", 2026, 12, 11, 120),
    mkEvent("3", "t1", 2026, 12, 12, 120),
    mkEvent("4", "t1", 2026, 12, 13, 120),
    mkEvent("5", "t1", 2026, 12, 17, 120),
    mkEvent("6", "t1", 2026, 12, 18, 120),
  ];
  expect(computeStreaks(events, NOW)).toEqual({ current: 2, best: 4 });
});

test("buildArtistIdMap matches normalized artist names and stats store avoids tick churn & double-counting", async () => {
  setActivePinia(createPinia());
  const store = useStatsStore();
  await store.clear();

  const tracks: Record<string, StatsTrackMeta> = {
    t1: {
      id: "t1",
      title: "Track",
      artists: [{ id: "aid-1", name: "Test Artist" }],
      albumId: null,
      albumTitle: null,
      cover: null,
      durationMs: 180_000,
    },
  };
  const idMap = buildArtistIdMap(tracks);
  expect(idMap.get("test artist")).toBe("aid-1");

  const track: Track = {
    id: "t1",
    title: "Track",
    artists: [{ id: "aid-1", name: "Test Artist" }],
    album_id: null,
    album_title: null,
    cover_url: null,
    duration_ms: 180_000,
    available: true,
  };

  const baseVersion = store.version;
  store.prepare(track);
  store.markPlaying();
  store.tick(2);
  store.tick(2);
  store.tick(2);
  // Ticks must NOT bump reactive version before checkpoint/flush.
  expect(store.version).toBe(baseVersion);

  // First flush persists 6s
  store.flush("pause");
  expect(store.version).toBe(baseVersion + 1);
  expect(store.summary("7d").current.totalSeconds).toBe(6);

  // Subsequent ticks + complete must UPDATE the same sid (no double-counting!)
  store.tick(4);
  store.complete();
  expect(store.summary("7d").current.totalSeconds).toBe(10);
  expect(store.eventCount).toBe(1);
});

test("historyCount excludes <3s events and counts matches beyond pagination limit", async () => {
  setActivePinia(createPinia());
  const store = useStatsStore();
  await store.clear();

  const events: PlayEventV2[] = [
    mkEvent("skip", "t1", 2026, 12, 18, 2, 180_000, false),
  ];
  for (let i = 0; i < 120; i++) {
    events.push(mkEvent(`m-${i}`, "t1", 2026, 12, 18, 30, 180_000, false));
  }
  events.push(mkEvent("other", "t2", 2026, 12, 18, 45, 180_000, true));

  store.applySnapshot({
    version: 2,
    events,
    tracks: {
      t1: {
        id: "t1",
        title: "Midnight Song",
        artists: [{ id: "a1", name: "Alpha" }],
        albumId: null,
        albumTitle: null,
        cover: null,
        durationMs: 180_000,
      },
      t2: {
        id: "t2",
        title: "Sunrise",
        artists: [{ id: "a2", name: "Beta" }],
        albumId: null,
        albumTitle: null,
        cover: null,
        durationMs: 180_000,
      },
    },
    warning: "Файл метаданных повреждён",
  });

  expect(store.storageError).toBe("Файл метаданных повреждён");
  expect(store.eventCount).toBe(122);
  expect(store.historyCount()).toBe(121);
  expect(store.historyCount("midnight")).toBe(120);
  expect(store.historyCount("beta")).toBe(1);
  expect(store.historyCount("missing")).toBe(0);

  // Applying a clean snapshot clears the warning.
  store.applySnapshot({ version: 2, events: [], tracks: {} });
  expect(store.storageError).toBeNull();
});
