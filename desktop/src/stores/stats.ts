import { defineStore } from "pinia";
import { api } from "@/api/client";
import type { PlayEventV2, StatsSnapshot, StatsTrackMeta, Track } from "@/api/types";
import { createLogger } from "@/lib/log";
import {
  buildArtistIdMap,
  buildSeries,
  computeHeatmap,
  computeHourlyActivity,
  computePercentDelta,
  computePeriodRange,
  computeStreaks,
  computeSummary,
  computeTopAlbums,
  computeTopArtists,
  computeTopTracks,
  dayKey,
  isCountedPlay,
  migrateLegacyEvents,
  previousPeriodRange,
  type LegacyPlayEvent,
  type PeriodRange,
  type RankRow,
  type RankSort,
  type SeriesGranularity,
  type StatsPeriod,
} from "@/lib/statsAnalytics";

export type { PeriodRange, RankRow, RankSort, SeriesGranularity, StatsPeriod };

const LEGACY_KEY = "mashiro.stats";
const MIGRATED_KEY = "mashiro.stats.migrated.v2";
const BACKUP_KEY = "mashiro.stats.backup.v1";
const CHECKPOINT_INTERVAL_MS = 30_000;
const MIN_PERSIST_SECONDS = 1;

const log = createLogger("stats");

export interface ActivePlaySession {
  sid: string;
  track: StatsTrackMeta;
  startedAt: number;
  lastTickAt: number;
  seconds: number;
  confirmedPlaying: boolean;
  persisted: boolean;
  src: string;
  fin: boolean;
  days: Record<string, number>;
}

export interface RecentHistoryItem {
  sid: string;
  tid: string;
  title: string;
  artist: string;
  artistId: string;
  albumId: string | null;
  cover: string | null;
  at: number;
  seconds: number;
  durationMs: number | null;
  counted: boolean;
  finished: boolean;
  src: string;
}

// Non-reactive backing store so 4x/sec player ticks never trigger Vue Proxy traps
// or re-run analytics across thousands of events.
let rawEvents: PlayEventV2[] = [];
let rawTracks: Record<string, StatsTrackMeta> = {};
let eventIndex = new Map<string, number>();
let artistIdMap = new Map<string, string>();
let rangeCache = new Map<string, PeriodRange>();
let rangeCacheVersion = -1;
let rangeCacheDay = "";
let activeSession: ActivePlaySession | null = null;
let loadPromise: Promise<void> | null = null;
let lastCheckpointAt = 0;
let writeQueue: Promise<void> = Promise.resolve();

function enqueueWrite(task: () => Promise<void>) {
  writeQueue = writeQueue.then(task, task).catch((err) => {
    log.warn("stats write failed", err);
  });
}

async function flushPendingWrites() {
  await writeQueue;
}

function makeSessionId(trackId: string, now: number): string {
  const rand = Math.random().toString(36).slice(2, 8);
  return `${now}-${trackId}-${rand}`;
}

function trackToMeta(track: Track): StatsTrackMeta {
  return {
    id: track.id,
    title: track.title || "Без названия",
    artists: (track.artists ?? [])
      .filter((a) => a && (a.id || a.name))
      .map((a) => ({ id: a.id ?? "", name: a.name ?? "" })),
    albumId: track.album_id ?? null,
    albumTitle: track.album_title ?? null,
    cover: track.cover_url ?? null,
    durationMs:
      track.duration_ms && track.duration_ms > 0 ? track.duration_ms : null,
  };
}

function isTauriEnv(): boolean {
  return (
    typeof window !== "undefined" &&
    ("__TAURI_INTERNALS__" in window || "__TAURI__" in window)
  );
}

function readLegacyEvents(): LegacyPlayEvent[] {
  try {
    const raw = localStorage.getItem(LEGACY_KEY);
    if (!raw) return [];
    const parsed: unknown = JSON.parse(raw);
    return Array.isArray(parsed) ? (parsed as LegacyPlayEvent[]) : [];
  } catch {
    return [];
  }
}

function sessionToEvent(session: ActivePlaySession): PlayEventV2 {
  const cleanDays: Record<string, number> = {};
  for (const d in session.days) {
    const rounded = Math.round(session.days[d]! * 10) / 10;
    if (rounded > 0) cleanDays[d] = rounded;
  }
  return {
    sid: session.sid,
    tid: session.track.id,
    at: session.startedAt,
    end: Math.max(session.startedAt, session.lastTickAt),
    sec: Math.round(session.seconds * 10) / 10,
    dur: session.track.durationMs,
    src: session.src,
    fin: session.fin,
    days: cleanDays,
  };
}

function rebuildIndexes() {
  const idx = new Map<string, number>();
  for (let i = 0; i < rawEvents.length; i++) {
    idx.set(rawEvents[i]!.sid, i);
  }
  eventIndex = idx;
  artistIdMap = buildArtistIdMap(rawTracks);
  rangeCache.clear();
  rangeCacheVersion = -1;
}

function getCachedRange(version: number, period: StatsPeriod): PeriodRange {
  const today = dayKey(Date.now());
  if (rangeCacheVersion !== version || rangeCacheDay !== today) {
    rangeCache.clear();
    rangeCacheVersion = version;
    rangeCacheDay = today;
  }
  let cached = rangeCache.get(period);
  if (!cached) {
    cached = computePeriodRange(rawEvents, period);
    rangeCache.set(period, cached);
  }
  return cached;
}

export const useStatsStore = defineStore("stats", {
  state: () => ({
    version: 0,
    loaded: false,
    loading: false,
    migratedLegacyCount: 0,
    storageError: null as string | null,
  }),

  getters: {
    eventCount(s): number {
      void s.version;
      return rawEvents.length;
    },

    periodRange:
      (s) =>
      (period: StatsPeriod): PeriodRange => {
        return getCachedRange(s.version, period);
      },

    summary:
      (s) =>
      (period: StatsPeriod, preRange?: PeriodRange) => {
        const range = preRange ?? getCachedRange(s.version, period);
        const current = computeSummary(rawEvents, rawTracks, range);
        const prevRange = previousPeriodRange(range);
        const canCompare =
          period !== "all" &&
          range.earliestDay !== null &&
          range.earliestDay <= prevRange.toDay;
        const previous = canCompare
          ? computeSummary(rawEvents, rawTracks, prevRange)
          : null;
        return {
          range,
          current,
          secondsDelta: previous
            ? computePercentDelta(current.totalSeconds, previous.totalSeconds)
            : null,
          playsDelta: previous
            ? computePercentDelta(current.totalPlays, previous.totalPlays)
            : null,
        };
      },

    series:
      (s) =>
      (
        period: StatsPeriod,
        granularity: SeriesGranularity,
        preRange?: PeriodRange,
      ) => {
        const range = preRange ?? getCachedRange(s.version, period);
        return buildSeries(rawEvents, rawTracks, range, granularity);
      },

    topTracks:
      (s) =>
      (
        period: StatsPeriod,
        sort: RankSort = "time",
        limit = 10,
        preRange?: PeriodRange,
      ): RankRow[] => {
        const range = preRange ?? getCachedRange(s.version, period);
        return computeTopTracks(rawEvents, rawTracks, range, sort, limit);
      },

    topArtists:
      (s) =>
      (
        period: StatsPeriod,
        sort: RankSort = "time",
        limit = 10,
        includeFeatures = true,
        preRange?: PeriodRange,
      ): RankRow[] => {
        const range = preRange ?? getCachedRange(s.version, period);
        return computeTopArtists(
          rawEvents,
          rawTracks,
          range,
          sort,
          limit,
          includeFeatures,
          artistIdMap,
        );
      },

    topAlbums:
      (s) =>
      (
        period: StatsPeriod,
        sort: RankSort = "time",
        limit = 10,
        preRange?: PeriodRange,
      ): RankRow[] => {
        const range = preRange ?? getCachedRange(s.version, period);
        return computeTopAlbums(rawEvents, rawTracks, range, sort, limit);
      },

    hourly:
      (s) =>
      (period: StatsPeriod, preRange?: PeriodRange) => {
        const range = preRange ?? getCachedRange(s.version, period);
        return computeHourlyActivity(rawEvents, range);
      },

    heatmap:
      (s) =>
      (weeks = 52) => {
        void s.version;
        return computeHeatmap(rawEvents, weeks);
      },

    streaks(s) {
      void s.version;
      return computeStreaks(rawEvents);
    },

    recentTracks(s): (limit?: number) => RecentHistoryItem[] {
      void s.version;
      return (limit = 14) => {
        const seen = new Set<string>();
        const out: RecentHistoryItem[] = [];
        for (let i = rawEvents.length - 1; i >= 0 && out.length < limit; i--) {
          const ev = rawEvents[i]!;
          const meta = rawTracks[ev.tid];
          if (!meta) continue;
          const dur = ev.dur ?? meta.durationMs ?? null;
          if (!isCountedPlay(ev.sec, dur) || seen.has(ev.tid)) continue;
          seen.add(ev.tid);
          out.push({
            sid: ev.sid,
            tid: ev.tid,
            title: meta.title,
            artist: meta.artists.map((a) => a.name).filter(Boolean).join(", "),
            artistId: meta.artists[0]?.id ?? "",
            albumId: meta.albumId ?? null,
            cover: meta.cover ?? null,
            at: ev.at,
            seconds: ev.sec,
            durationMs: dur,
            counted: true,
            finished: ev.fin,
            src: ev.src,
          });
        }
        return out;
      };
    },

    historyCount(s): (query?: string) => number {
      void s.version;
      return (query = "") => {
        const q = query.trim().toLowerCase();
        let count = 0;
        for (let i = 0; i < rawEvents.length; i++) {
          const ev = rawEvents[i]!;
          if (ev.sec < 3) continue;
          if (!q) {
            count += 1;
            continue;
          }
          const meta = rawTracks[ev.tid];
          const title = meta?.title ?? "Без названия";
          const artist = (meta?.artists ?? [])
            .map((a) => a.name)
            .filter(Boolean)
            .join(", ");
          if (
            title.toLowerCase().includes(q) ||
            artist.toLowerCase().includes(q)
          ) {
            count += 1;
          }
        }
        return count;
      };
    },

    historyLog(s): (limit?: number, query?: string) => RecentHistoryItem[] {
      void s.version;
      return (limit = 100, query = "") => {
        const q = query.trim().toLowerCase();
        const out: RecentHistoryItem[] = [];
        for (let i = rawEvents.length - 1; i >= 0 && out.length < limit; i--) {
          const ev = rawEvents[i]!;
          if (ev.sec < 3) continue;
          const meta = rawTracks[ev.tid];
          const title = meta?.title ?? "Без названия";
          const artist = (meta?.artists ?? [])
            .map((a) => a.name)
            .filter(Boolean)
            .join(", ");
          if (
            q &&
            !title.toLowerCase().includes(q) &&
            !artist.toLowerCase().includes(q)
          ) {
            continue;
          }
          const dur = ev.dur ?? meta?.durationMs ?? null;
          out.push({
            sid: ev.sid,
            tid: ev.tid,
            title,
            artist,
            artistId: meta?.artists?.[0]?.id ?? "",
            albumId: meta?.albumId ?? null,
            cover: meta?.cover ?? null,
            at: ev.at,
            seconds: ev.sec,
            durationMs: dur,
            counted: isCountedPlay(ev.sec, dur),
            finished: ev.fin,
            src: ev.src,
          });
        }
        return out;
      };
    },
  },

  actions: {
    applySnapshot(snapshot: StatsSnapshot) {
      rawEvents = snapshot.events ?? [];
      rawTracks = snapshot.tracks ?? {};
      rebuildIndexes();
      this.storageError = snapshot.warning ?? null;
      this.version += 1;
    },

    upsertInMemory(event: PlayEventV2, track: StatsTrackMeta) {
      const existing = eventIndex.get(event.sid);
      if (existing !== undefined) {
        rawEvents[existing] = event;
      } else {
        eventIndex.set(event.sid, rawEvents.length);
        rawEvents.push(event);
      }

      const prevMeta = rawTracks[track.id];
      if (!prevMeta) {
        rawTracks[track.id] = track;
        for (const a of track.artists) {
          const norm = a.name.trim().toLowerCase();
          if (a.id && norm && !artistIdMap.has(norm)) artistIdMap.set(norm, a.id);
        }
      } else {
        const nextArtists = track.artists.length ? track.artists : prevMeta.artists;
        rawTracks[track.id] = {
          id: track.id,
          title: track.title || prevMeta.title,
          artists: nextArtists,
          albumId: track.albumId ?? prevMeta.albumId,
          albumTitle: track.albumTitle ?? prevMeta.albumTitle,
          cover: track.cover ?? prevMeta.cover,
          durationMs: track.durationMs ?? prevMeta.durationMs,
        };
        for (const a of nextArtists) {
          const norm = a.name.trim().toLowerCase();
          if (a.id && norm && !artistIdMap.has(norm)) artistIdMap.set(norm, a.id);
        }
      }

      this.version += 1;
    },

    async ensureLoaded() {
      if (this.loaded) return;
      if (loadPromise) return loadPromise;
      loadPromise = this.init().finally(() => {
        loadPromise = null;
      });
      return loadPromise;
    },

    async init() {
      this.loading = true;
      this.storageError = null;
      try {
        if (!isTauriEnv()) {
          const legacy = readLegacyEvents();
          if (legacy.length) {
            const migrated = migrateLegacyEvents(legacy);
            rawEvents = migrated.events;
            rawTracks = migrated.tracks;
            rebuildIndexes();
            this.version += 1;
          }
          this.loaded = true;
          return;
        }

        let snapshot = await api.statsLoad();
        const alreadyMigrated = localStorage.getItem(MIGRATED_KEY) === "1";
        if (!alreadyMigrated) {
          const legacy = readLegacyEvents();
          if (legacy.length > 0) {
            try {
              if (!localStorage.getItem(BACKUP_KEY)) {
                const raw = localStorage.getItem(LEGACY_KEY);
                if (raw) localStorage.setItem(BACKUP_KEY, raw);
              }
            } catch {
              // Quota might be tight; continue migration to disk regardless.
            }
            const migrated = migrateLegacyEvents(legacy);
            if (migrated.events.length > 0) {
              snapshot = await api.statsImportBatch(
                migrated.events,
                migrated.tracks,
                false,
              );
              this.migratedLegacyCount = migrated.events.length;
              log.info(
                `migrated ${migrated.events.length} legacy stats events to disk`,
              );
            }
          }
          try {
            localStorage.setItem(MIGRATED_KEY, "1");
          } catch {}
        }

        this.applySnapshot(snapshot);
        this.loaded = true;
      } catch (err) {
        this.storageError =
          err instanceof Error ? err.message : "Не удалось загрузить статистику";
        log.warn("stats init failed", err);
        if (!rawEvents.length) {
          const legacy = readLegacyEvents();
          if (legacy.length) {
            const migrated = migrateLegacyEvents(legacy);
            rawEvents = migrated.events;
            rawTracks = migrated.tracks;
            rebuildIndexes();
            this.version += 1;
          }
        }
        this.loaded = true;
      } finally {
        this.loading = false;
      }
    },

    prepare(track: Track, src = "yandex") {
      if (!track?.id) return;
      const now = Date.now();
      if (activeSession && activeSession.track.id !== track.id) {
        this.flush("switch");
      }
      if (
        activeSession &&
        activeSession.track.id === track.id &&
        activeSession.seconds < 2 &&
        now - activeSession.startedAt < 10_000
      ) {
        activeSession.track = trackToMeta(track);
        return;
      }
      activeSession = {
        sid: makeSessionId(track.id, now),
        track: trackToMeta(track),
        startedAt: now,
        lastTickAt: now,
        seconds: 0,
        confirmedPlaying: false,
        persisted: false,
        src,
        fin: false,
        days: {},
      };
      lastCheckpointAt = now;
    },

    markPlaying() {
      if (!activeSession) return;
      const now = Date.now();
      if (!activeSession.confirmedPlaying) {
        activeSession.startedAt = now;
        activeSession.lastTickAt = now;
        activeSession.confirmedPlaying = true;
      }
    },

    tick(seconds: number) {
      if (!(seconds > 0) || seconds > 6) return;
      if (!activeSession) return;
      const now = Date.now();
      if (!activeSession.confirmedPlaying) {
        activeSession.confirmedPlaying = true;
        activeSession.startedAt = now;
      }
      activeSession.seconds += seconds;
      activeSession.lastTickAt = now;
      const dk = dayKey(now);
      activeSession.days[dk] = (activeSession.days[dk] ?? 0) + seconds;

      if (
        activeSession.seconds >= MIN_PERSIST_SECONDS &&
        now - lastCheckpointAt >= CHECKPOINT_INTERVAL_MS
      ) {
        lastCheckpointAt = now;
        this.persistSession(activeSession);
      }
    },

    complete() {
      if (!activeSession) return;
      activeSession.fin = true;
      this.flush("complete");
    },

    restart(track: Track, src?: string) {
      const prevSrc = activeSession?.src ?? src ?? "yandex";
      if (activeSession) {
        this.flush("restart");
      }
      const now = Date.now();
      activeSession = {
        sid: makeSessionId(track.id, now),
        track: trackToMeta(track),
        startedAt: now,
        lastTickAt: now,
        seconds: 0,
        confirmedPlaying: true,
        persisted: false,
        src: src ?? prevSrc,
        fin: false,
        days: {},
      };
      lastCheckpointAt = now;
    },

    persistSession(session: ActivePlaySession) {
      if (session.seconds < MIN_PERSIST_SECONDS) return;
      const ev = sessionToEvent(session);
      const track = { ...session.track };
      session.persisted = true;
      this.upsertInMemory(ev, track);
      if (isTauriEnv()) {
        enqueueWrite(() => api.statsUpsertEvent(ev, track));
      }
    },

    flush(reason = "manual") {
      if (!activeSession) return;
      if (activeSession.seconds >= MIN_PERSIST_SECONDS) {
        this.persistSession(activeSession);
        lastCheckpointAt = Date.now();
      }
      if (reason === "switch" || reason === "complete" || reason === "restart") {
        activeSession = null;
      }
    },

    async exportJson(): Promise<string> {
      this.flush("export");
      if (isTauriEnv()) {
        await flushPendingWrites();
        return api.statsExportJson();
      }
      return JSON.stringify(
        {
          version: 2,
          exportedAt: Date.now(),
          events: rawEvents,
          tracks: rawTracks,
        },
        null,
        2,
      );
    },

    async importJson(raw: string, replace = false): Promise<number> {
      const parsed: unknown = JSON.parse(raw);
      let importedEvents: PlayEventV2[] = [];
      let importedTracks: Record<string, StatsTrackMeta> = {};

      if (Array.isArray(parsed)) {
        const migrated = migrateLegacyEvents(parsed as LegacyPlayEvent[]);
        importedEvents = migrated.events;
        importedTracks = migrated.tracks;
      } else if (parsed && typeof parsed === "object") {
        const obj = parsed as Partial<StatsSnapshot>;
        if (
          !Array.isArray(obj.events) ||
          typeof obj.tracks !== "object" ||
          !obj.tracks
        ) {
          throw new Error("Неверный формат файла статистики");
        }
        importedEvents = obj.events;
        importedTracks = obj.tracks;
      } else {
        throw new Error("Неверный формат файла статистики");
      }

      if (isTauriEnv()) {
        await flushPendingWrites();
        const snapshot = await api.statsImportBatch(
          importedEvents,
          importedTracks,
          replace,
        );
        this.applySnapshot(snapshot);
      } else {
        if (replace) {
          rawEvents = [];
          rawTracks = {};
          rebuildIndexes();
        }
        for (const ev of importedEvents) {
          const meta = importedTracks[ev.tid];
          if (meta) this.upsertInMemory(ev, meta);
        }
        this.version += 1;
      }
      return importedEvents.length;
    },

    async clear() {
      activeSession = null;
      rawEvents = [];
      rawTracks = {};
      rebuildIndexes();
      this.storageError = null;
      this.version += 1;
      if (isTauriEnv()) {
        await flushPendingWrites();
        await api.statsClear();
      }
      try {
        localStorage.removeItem(LEGACY_KEY);
        localStorage.removeItem(BACKUP_KEY);
        localStorage.setItem(MIGRATED_KEY, "1");
      } catch {}
    },
  },
});
