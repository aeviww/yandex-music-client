import type {
  PlayEventV2,
  StatsArtistMeta,
  StatsTrackMeta,
} from "@/api/types";

export const DAY_MS = 86_400_000;

export type StatsPeriod = "7d" | "30d" | "90d" | "365d" | "all";
export type SeriesGranularity = "day" | "week" | "month";
export type RankSort = "time" | "plays";

export interface LegacyPlayEvent {
  id: string;
  title: string;
  artist: string;
  artistId?: string;
  albumId?: string | null;
  cover?: string | null;
  at: number;
  seconds: number;
}

export interface RankRow {
  key: string;
  label: string;
  sub: string;
  cover: string | null;
  plays: number;
  seconds: number;
  artistId: string;
  albumId: string | null;
}

export interface SeriesPoint {
  key: string;
  label: string;
  fullLabel: string;
  seconds: number;
  plays: number;
  topArtist: string;
}

export interface HeatmapCell {
  day: string;
  label: string;
  seconds: number;
  plays: number;
  level: 0 | 1 | 2 | 3 | 4;
  future: boolean;
}

export interface PeriodRange {
  period: StatsPeriod;
  fromMs: number;
  toMs: number;
  fromDay: string;
  toDay: string;
  calendarDays: number;
  activeDays: number;
  effectiveDays: number;
  earliestDay: string | null;
}

export interface PeriodSummary {
  totalSeconds: number;
  totalPlays: number;
  totalEvents: number;
  finishedRate: number;
  uniqueTracks: number;
  uniqueArtists: number;
  activeDays: number;
  effectiveDays: number;
  avgPerActiveDaySec: number;
  avgPerElapsedDaySec: number;
  peakDay: { day: string; label: string; seconds: number } | null;
}

export interface StreakInfo {
  current: number;
  best: number;
}

const MONTH_SHORT = [
  "янв",
  "фев",
  "мар",
  "апр",
  "май",
  "июн",
  "июл",
  "авг",
  "сен",
  "окт",
  "ноя",
  "дек",
];

const MONTH_GENITIVE = [
  "января",
  "февраля",
  "марта",
  "апреля",
  "мая",
  "июня",
  "июля",
  "августа",
  "сентября",
  "октября",
  "ноября",
  "декабря",
];

export function startOfDay(value: number | Date): number {
  const d = new Date(value);
  return new Date(d.getFullYear(), d.getMonth(), d.getDate()).getTime();
}

export function dayKey(value: number | Date): string {
  const d = new Date(value);
  const y = d.getFullYear();
  const m = String(d.getMonth() + 1).padStart(2, "0");
  const day = String(d.getDate()).padStart(2, "0");
  return `${y}-${m}-${day}`;
}

export function monthKeyFromDay(day: string): string {
  return day.slice(0, 7);
}

export function parseDayKey(day: string): Date {
  const [y, m, d] = day.split("-").map(Number);
  return new Date(y || 1970, (m || 1) - 1, d || 1);
}

export function addDays(date: Date, delta: number): Date {
  return new Date(date.getFullYear(), date.getMonth(), date.getDate() + delta);
}

export function shortDayLabel(day: string): string {
  const d = parseDayKey(day);
  return `${d.getDate()}.${String(d.getMonth() + 1).padStart(2, "0")}`;
}

export function longDayLabel(day: string): string {
  const d = parseDayKey(day);
  return `${d.getDate()} ${MONTH_GENITIVE[d.getMonth()]} ${d.getFullYear()}`;
}

export function shortMonthLabel(month: string): string {
  const [, m] = month.split("-").map(Number);
  return MONTH_SHORT[(m || 1) - 1] ?? month;
}

export function longMonthLabel(month: string): string {
  const [y, m] = month.split("-").map(Number);
  return `${MONTH_SHORT[(m || 1) - 1] ?? month} ${y || ""}`.trim();
}

export function mondayOf(date: Date): Date {
  const dow = date.getDay();
  const shift = dow === 0 ? -6 : 1 - dow;
  return addDays(date, shift);
}

/**
 * Play counting rule:
 * - If track duration is known: >= min(30s, 50% of duration), with a 3s floor against accidental taps.
 * - If duration is unknown: >= 20s (matches legacy behavior).
 */
export function isCountedPlay(
  seconds: number,
  durationMs: number | null | undefined,
): boolean {
  if (!(seconds > 0)) return false;
  if (durationMs && durationMs > 0) {
    const durSec = durationMs / 1000;
    const threshold = Math.max(3, Math.min(30, durSec * 0.5));
    return seconds >= threshold;
  }
  return seconds >= 20;
}

export function splitByLocalDay(
  startMs: number,
  endMs: number,
  seconds: number,
): Record<string, number> {
  const clean = Math.max(0, Math.round(seconds * 10) / 10);
  if (clean <= 0) return {};
  const startDay = dayKey(startMs);
  const endDay = dayKey(endMs);
  if (startDay === endDay || endMs <= startMs) {
    return { [startDay]: clean };
  }
  const totalSpan = endMs - startMs;
  const out: Record<string, number> = {};
  let cursor = startMs;
  let assigned = 0;
  let guard = 0;
  while (cursor < endMs && guard < 14) {
    guard += 1;
    const curDate = new Date(cursor);
    const nextMidnight = new Date(
      curDate.getFullYear(),
      curDate.getMonth(),
      curDate.getDate() + 1,
    ).getTime();
    const sliceEnd = Math.min(endMs, nextMidnight);
    const key = dayKey(cursor);
    const share =
      sliceEnd >= endMs
        ? Math.max(0, Math.round((clean - assigned) * 10) / 10)
        : Math.round(((sliceEnd - cursor) / totalSpan) * clean * 10) / 10;
    if (share > 0) {
      out[key] = Math.round(((out[key] ?? 0) + share) * 10) / 10;
      assigned += share;
    }
    cursor = sliceEnd;
  }
  if (!Object.keys(out).length) return { [startDay]: clean };
  return out;
}

export function eventDays(event: PlayEventV2): Record<string, number> {
  if (event.days) {
    for (const _ in event.days) return event.days;
  }
  if (event.sec > 0) {
    return { [dayKey(event.at)]: event.sec };
  }
  return {};
}

function iterateEventDays(
  event: PlayEventV2,
  fn: (day: string, seconds: number) => void,
): void {
  const days = event.days;
  let found = false;
  if (days) {
    for (const d in days) {
      found = true;
      const s = days[d]!;
      if (s > 0) fn(d, s);
    }
  }
  if (!found && event.sec > 0) {
    fn(dayKey(event.at), event.sec);
  }
}

export function eventSecondsInDays(
  event: PlayEventV2,
  fromDay: string,
  toDay: string,
): number {
  const days = event.days;
  let sum = 0;
  let found = false;
  if (days) {
    for (const d in days) {
      found = true;
      const s = days[d]!;
      if (s > 0 && d >= fromDay && d <= toDay) sum += s;
    }
  }
  if (!found && event.sec > 0) {
    const d = dayKey(event.at);
    if (d >= fromDay && d <= toDay) sum = event.sec;
  }
  return sum;
}

export function periodDaysCount(period: StatsPeriod): number | null {
  switch (period) {
    case "7d":
      return 7;
    case "30d":
      return 30;
    case "90d":
      return 90;
    case "365d":
      return 365;
    case "all":
      return null;
  }
}

export function earliestEventDay(events: PlayEventV2[]): string | null {
  let min: string | null = null;
  for (const ev of events) {
    if (ev.sec <= 0) continue;
    iterateEventDays(ev, (d) => {
      if (min === null || d < min) min = d;
    });
  }
  return min;
}

export function computePeriodRange(
  events: PlayEventV2[],
  period: StatsPeriod,
  now = Date.now(),
): PeriodRange {
  const todayStart = startOfDay(now);
  const toDay = dayKey(todayStart);
  const toMs = todayStart + DAY_MS - 1;
  const earliest = earliestEventDay(events);
  const requested = periodDaysCount(period);

  let fromMs: number;
  let fromDay: string;
  let calendarDays: number;

  if (requested === null) {
    if (earliest) {
      fromMs = parseDayKey(earliest).getTime();
      fromDay = earliest;
      calendarDays = Math.max(
        1,
        Math.round((todayStart - fromMs) / DAY_MS) + 1,
      );
    } else {
      fromMs = todayStart - 6 * DAY_MS;
      fromDay = dayKey(fromMs);
      calendarDays = 7;
    }
  } else {
    fromMs = todayStart - Math.max(0, requested - 1) * DAY_MS;
    fromDay = dayKey(fromMs);
    calendarDays = requested;
  }

  const activeSet = new Set<string>();
  for (const ev of events) {
    iterateEventDays(ev, (d) => {
      if (d >= fromDay && d <= toDay) activeSet.add(d);
    });
  }

  let effectiveDays = calendarDays;
  if (earliest) {
    const earliestMs = parseDayKey(earliest).getTime();
    const clampedStart = Math.max(fromMs, earliestMs);
    effectiveDays = Math.max(
      1,
      Math.round((todayStart - clampedStart) / DAY_MS) + 1,
    );
  }

  return {
    period,
    fromMs,
    toMs,
    fromDay,
    toDay,
    calendarDays,
    activeDays: activeSet.size,
    effectiveDays: Math.min(calendarDays, Math.max(1, effectiveDays)),
    earliestDay: earliest,
  };
}

export function previousPeriodRange(range: PeriodRange): PeriodRange {
  const span = range.calendarDays;
  const prevToMs = range.fromMs - 1;
  const prevToStart = startOfDay(prevToMs);
  const prevFromMs = prevToStart - Math.max(0, span - 1) * DAY_MS;
  return {
    period: range.period,
    fromMs: prevFromMs,
    toMs: prevToStart + DAY_MS - 1,
    fromDay: dayKey(prevFromMs),
    toDay: dayKey(prevToStart),
    calendarDays: span,
    activeDays: 0,
    effectiveDays: span,
    earliestDay: range.earliestDay,
  };
}

export function defaultGranularity(range: PeriodRange): SeriesGranularity {
  if (range.calendarDays <= 35) return "day";
  if (range.calendarDays <= 100) return "day";
  if (range.calendarDays <= 400) return "month";
  return "month";
}

function primaryArtistLabel(meta: StatsTrackMeta | undefined): string {
  return meta?.artists?.[0]?.name || "";
}

export function computeSummary(
  events: PlayEventV2[],
  tracks: Record<string, StatsTrackMeta>,
  range: PeriodRange,
): PeriodSummary {
  let totalSeconds = 0;
  let totalPlays = 0;
  let totalEvents = 0;
  let finishedCount = 0;
  const uniqueTracks = new Set<string>();
  const uniqueArtists = new Set<string>();
  const dailySeconds = new Map<string, number>();

  for (const ev of events) {
    iterateEventDays(ev, (d, s) => {
      if (d >= range.fromDay && d <= range.toDay) {
        totalSeconds += s;
        dailySeconds.set(d, (dailySeconds.get(d) ?? 0) + s);
      }
    });

    if (ev.at >= range.fromMs && ev.at <= range.toMs) {
      const meta = tracks[ev.tid];
      const dur = ev.dur ?? meta?.durationMs ?? null;
      if (ev.sec >= 3) totalEvents += 1;
      if (ev.fin) finishedCount += 1;
      if (isCountedPlay(ev.sec, dur)) {
        totalPlays += 1;
        uniqueTracks.add(ev.tid);
        const artists = meta?.artists ?? [];
        for (const a of artists) {
          if (a.id || a.name) uniqueArtists.add(a.id || a.name.toLowerCase());
        }
      }
    }
  }

  let peakDay: PeriodSummary["peakDay"] = null;
  for (const [day, sec] of dailySeconds.entries()) {
    if (!peakDay || sec > peakDay.seconds) {
      peakDay = { day, label: longDayLabel(day), seconds: sec };
    }
  }

  const activeDays = dailySeconds.size;
  const effectiveDays = Math.max(1, range.effectiveDays);
  const finishedRate =
    totalEvents > 0
      ? Math.min(100, Math.round((Math.max(finishedCount, 0) / totalEvents) * 100))
      : 0;

  return {
    totalSeconds,
    totalPlays,
    totalEvents,
    finishedRate,
    uniqueTracks: uniqueTracks.size,
    uniqueArtists: uniqueArtists.size,
    activeDays,
    effectiveDays,
    avgPerActiveDaySec: activeDays > 0 ? totalSeconds / activeDays : 0,
    avgPerElapsedDaySec: totalSeconds / effectiveDays,
    peakDay,
  };
}

export function computePercentDelta(
  current: number,
  previous: number,
): number | null {
  if (!(previous > 0)) return null;
  return Math.round(((current - previous) / previous) * 100);
}

export function buildSeries(
  events: PlayEventV2[],
  tracks: Record<string, StatsTrackMeta>,
  range: PeriodRange,
  granularity: SeriesGranularity,
): SeriesPoint[] {
  const buckets = new Map<
    string,
    {
      label: string;
      fullLabel: string;
      seconds: number;
      plays: number;
      artists: Map<string, number>;
    }
  >();

  const fromDate = parseDayKey(range.fromDay);
  const toDate = parseDayKey(range.toDay);

  if (granularity === "day") {
    for (
      let cur = new Date(fromDate);
      cur.getTime() <= toDate.getTime();
      cur = addDays(cur, 1)
    ) {
      const k = dayKey(cur);
      buckets.set(k, {
        label: shortDayLabel(k),
        fullLabel: longDayLabel(k),
        seconds: 0,
        plays: 0,
        artists: new Map(),
      });
    }
  } else if (granularity === "week") {
    for (
      let cur = mondayOf(fromDate);
      cur.getTime() <= toDate.getTime();
      cur = addDays(cur, 7)
    ) {
      const k = dayKey(cur);
      const end = addDays(cur, 6);
      const endKey = dayKey(end);
      buckets.set(k, {
        label: shortDayLabel(k),
        fullLabel: `${shortDayLabel(k)} – ${shortDayLabel(endKey)}`,
        seconds: 0,
        plays: 0,
        artists: new Map(),
      });
    }
  } else {
    let cur = new Date(fromDate.getFullYear(), fromDate.getMonth(), 1);
    const limit = new Date(toDate.getFullYear(), toDate.getMonth(), 1);
    while (cur.getTime() <= limit.getTime()) {
      const y = cur.getFullYear();
      const m = String(cur.getMonth() + 1).padStart(2, "0");
      const k = `${y}-${m}`;
      buckets.set(k, {
        label: shortMonthLabel(k),
        fullLabel: longMonthLabel(k),
        seconds: 0,
        plays: 0,
        artists: new Map(),
      });
      cur = new Date(y, cur.getMonth() + 1, 1);
    }
  }

  const weekKeyCache = granularity === "week" ? new Map<string, string>() : null;
  const bucketKeyForDay = (day: string): string => {
    if (granularity === "day") return day;
    if (granularity === "week") {
      let cached = weekKeyCache!.get(day);
      if (!cached) {
        cached = dayKey(mondayOf(parseDayKey(day)));
        weekKeyCache!.set(day, cached);
      }
      return cached;
    }
    return day.slice(0, 7);
  };

  for (const ev of events) {
    const meta = tracks[ev.tid];
    const artistName = primaryArtistLabel(meta);
    iterateEventDays(ev, (d, s) => {
      if (d < range.fromDay || d > range.toDay) return;
      const bk = bucketKeyForDay(d);
      const bucket = buckets.get(bk);
      if (!bucket) return;
      bucket.seconds += s;
      if (artistName) {
        bucket.artists.set(
          artistName,
          (bucket.artists.get(artistName) ?? 0) + s,
        );
      }
    });

    if (ev.at >= range.fromMs && ev.at <= range.toMs) {
      const dur = ev.dur ?? meta?.durationMs ?? null;
      if (isCountedPlay(ev.sec, dur)) {
        const bk = bucketKeyForDay(dayKey(ev.at));
        const bucket = buckets.get(bk);
        if (bucket) bucket.plays += 1;
      }
    }
  }

  return [...buckets.entries()].map(([key, b]) => {
    let topArtist = "";
    let bestSec = 0;
    for (const [name, sec] of b.artists.entries()) {
      if (sec > bestSec) {
        bestSec = sec;
        topArtist = name;
      }
    }
    return {
      key,
      label: b.label,
      fullLabel: b.fullLabel,
      seconds: b.seconds,
      plays: b.plays,
      topArtist,
    };
  });
}

function sortRows(rows: RankRow[], sort: RankSort): RankRow[] {
  return rows.sort((a, b) => {
    if (sort === "plays") {
      return b.plays - a.plays || b.seconds - a.seconds;
    }
    return b.seconds - a.seconds || b.plays - a.plays;
  });
}

export function computeTopTracks(
  events: PlayEventV2[],
  tracks: Record<string, StatsTrackMeta>,
  range: PeriodRange,
  sort: RankSort = "time",
  limit = 10,
): RankRow[] {
  const map = new Map<string, RankRow>();
  for (const ev of events) {
    const secInRange = eventSecondsInDays(ev, range.fromDay, range.toDay);
    const inRange = ev.at >= range.fromMs && ev.at <= range.toMs;
    if (secInRange <= 0 && !inRange) continue;

    const meta = tracks[ev.tid];
    const dur = ev.dur ?? meta?.durationMs ?? null;
    const counted = inRange && isCountedPlay(ev.sec, dur) ? 1 : 0;
    if (secInRange <= 0 && counted === 0) continue;

    let row = map.get(ev.tid);
    if (!row) {
      const artists = meta?.artists ?? [];
      row = {
        key: ev.tid,
        label: meta?.title || "Без названия",
        sub: artists.map((a) => a.name).filter(Boolean).join(", "),
        cover: meta?.cover ?? null,
        plays: 0,
        seconds: 0,
        artistId: artists[0]?.id ?? "",
        albumId: meta?.albumId ?? null,
      };
      map.set(ev.tid, row);
    }
    row.seconds += secInRange;
    row.plays += counted;
  }

  const filtered = [...map.values()].filter((r) =>
    sort === "plays" ? r.plays > 0 : r.seconds >= 5,
  );
  return sortRows(filtered, sort).slice(0, limit);
}

export function buildArtistIdMap(
  tracks: Record<string, StatsTrackMeta>,
): Map<string, string> {
  const idByNormName = new Map<string, string>();
  for (const id in tracks) {
    const meta = tracks[id];
    if (!meta?.artists) continue;
    for (const a of meta.artists) {
      const norm = a.name.trim().toLowerCase();
      if (a.id && norm && !idByNormName.has(norm)) {
        idByNormName.set(norm, a.id);
      }
    }
  }
  return idByNormName;
}

export function computeTopArtists(
  events: PlayEventV2[],
  tracks: Record<string, StatsTrackMeta>,
  range: PeriodRange,
  sort: RankSort = "time",
  limit = 10,
  includeFeatures = true,
  precomputedIdMap?: Map<string, string>,
): RankRow[] {
  const map = new Map<string, RankRow>();
  const idByNormName = precomputedIdMap ?? buildArtistIdMap(tracks);

  for (const ev of events) {
    const secInRange = eventSecondsInDays(ev, range.fromDay, range.toDay);
    const inRange = ev.at >= range.fromMs && ev.at <= range.toMs;
    if (secInRange <= 0 && !inRange) continue;

    const meta = tracks[ev.tid];
    const dur = ev.dur ?? meta?.durationMs ?? null;
    const counted = inRange && isCountedPlay(ev.sec, dur) ? 1 : 0;
    if (secInRange <= 0 && counted === 0) continue;

    const rawArtists = meta?.artists?.length
      ? meta.artists
      : [{ id: "", name: "Без исполнителя" }];
    const count = includeFeatures ? rawArtists.length : 1;
    let seen: Set<string> | null = count > 1 ? new Set<string>() : null;

    for (let i = 0; i < count; i++) {
      const a = rawArtists[i]!;
      const name = a.name.trim() || "Без исполнителя";
      const norm = name.toLowerCase();
      const canonicalId = a.id || idByNormName.get(norm) || "";
      const key = canonicalId || `name:${norm}`;
      if (seen) {
        if (seen.has(key)) continue;
        seen.add(key);
      }

      let row = map.get(key);
      if (!row) {
        row = {
          key,
          label: name,
          sub: "",
          cover: meta?.cover ?? null,
          plays: 0,
          seconds: 0,
          artistId: canonicalId,
          albumId: null,
        };
        map.set(key, row);
      } else if (!row.cover && meta?.cover) {
        row.cover = meta.cover;
      }
      row.seconds += secInRange;
      row.plays += counted;
    }
  }

  const filtered = [...map.values()].filter((r) =>
    sort === "plays" ? r.plays > 0 : r.seconds >= 5,
  );
  return sortRows(filtered, sort).slice(0, limit);
}

export function computeTopAlbums(
  events: PlayEventV2[],
  tracks: Record<string, StatsTrackMeta>,
  range: PeriodRange,
  sort: RankSort = "time",
  limit = 10,
): RankRow[] {
  const map = new Map<string, RankRow>();
  for (const ev of events) {
    const meta = tracks[ev.tid];
    if (!meta?.albumId) continue;

    const secInRange = eventSecondsInDays(ev, range.fromDay, range.toDay);
    const inRange = ev.at >= range.fromMs && ev.at <= range.toMs;
    if (secInRange <= 0 && !inRange) continue;

    const dur = ev.dur ?? meta.durationMs ?? null;
    const counted = inRange && isCountedPlay(ev.sec, dur) ? 1 : 0;
    if (secInRange <= 0 && counted === 0) continue;

    let row = map.get(meta.albumId);
    if (!row) {
      row = {
        key: meta.albumId,
        label: meta.albumTitle || meta.title || "Альбом",
        sub: meta.artists.map((a) => a.name).filter(Boolean).join(", "),
        cover: meta.cover ?? null,
        plays: 0,
        seconds: 0,
        artistId: meta.artists[0]?.id ?? "",
        albumId: meta.albumId,
      };
      map.set(meta.albumId, row);
    }
    row.seconds += secInRange;
    row.plays += counted;
  }

  const filtered = [...map.values()].filter((r) =>
    sort === "plays" ? r.plays > 0 : r.seconds >= 5,
  );
  return sortRows(filtered, sort).slice(0, limit);
}

export function computeHourlyActivity(
  events: PlayEventV2[],
  range: PeriodRange,
): Array<{ hour: number; label: string; seconds: number; plays: number }> {
  const hours = Array.from({ length: 24 }, (_, hour) => ({
    hour,
    label: `${String(hour).padStart(2, "0")}:00`,
    seconds: 0,
    plays: 0,
  }));

  for (const ev of events) {
    if (ev.at < range.fromMs || ev.at > range.toMs || ev.sec <= 0) continue;
    const h = new Date(ev.at).getHours();
    const bucket = hours[h];
    if (!bucket) continue;
    bucket.seconds += ev.sec;
    if (isCountedPlay(ev.sec, ev.dur)) bucket.plays += 1;
  }
  return hours;
}

export function computeHeatmap(
  events: PlayEventV2[],
  weeks = 52,
  now = Date.now(),
): HeatmapCell[][] {
  const today = new Date(startOfDay(now));
  const todayKey = dayKey(today);
  const currentMonday = mondayOf(today);
  const startMonday = addDays(currentMonday, -(weeks - 1) * 7);

  const byDaySec = new Map<string, number>();
  const byDayPlays = new Map<string, number>();
  for (const ev of events) {
    iterateEventDays(ev, (d, s) => {
      byDaySec.set(d, (byDaySec.get(d) ?? 0) + s);
    });
    if (isCountedPlay(ev.sec, ev.dur)) {
      const d = dayKey(ev.at);
      byDayPlays.set(d, (byDayPlays.get(d) ?? 0) + 1);
    }
  }

  const values = [...byDaySec.values()].filter((v) => v > 0).sort((a, b) => a - b);
  const q1 = values[Math.floor(values.length * 0.25)] ?? 0;
  const q2 = values[Math.floor(values.length * 0.5)] ?? 0;
  const q3 = values[Math.floor(values.length * 0.75)] ?? 0;

  const toLevel = (sec: number): 0 | 1 | 2 | 3 | 4 => {
    if (sec <= 0) return 0;
    if (values.length < 4) return sec > 0 ? 3 : 0;
    if (sec <= q1) return 1;
    if (sec <= q2) return 2;
    if (sec <= q3) return 3;
    return 4;
  };

  const columns: HeatmapCell[][] = [];
  for (let w = 0; w < weeks; w++) {
    const col: HeatmapCell[] = [];
    for (let d = 0; d < 7; d++) {
      const date = addDays(startMonday, w * 7 + d);
      const k = dayKey(date);
      const sec = byDaySec.get(k) ?? 0;
      col.push({
        day: k,
        label: longDayLabel(k),
        seconds: sec,
        plays: byDayPlays.get(k) ?? 0,
        level: k > todayKey ? 0 : toLevel(sec),
        future: k > todayKey,
      });
    }
    columns.push(col);
  }
  return columns;
}

export function computeStreaks(
  events: PlayEventV2[],
  now = Date.now(),
): StreakInfo {
  const days = new Set<string>();
  for (const ev of events) {
    iterateEventDays(ev, (d, s) => {
      if (s >= 60) days.add(d);
    });
  }
  if (!days.size) return { current: 0, best: 0 };

  const sorted = [...days].sort();
  let best = 1;
  let run = 1;
  for (let i = 1; i < sorted.length; i++) {
    const prev = parseDayKey(sorted[i - 1]!).getTime();
    const cur = parseDayKey(sorted[i]!).getTime();
    if (Math.round((cur - prev) / DAY_MS) === 1) {
      run += 1;
      if (run > best) best = run;
    } else {
      run = 1;
    }
  }

  const today = new Date(startOfDay(now));
  const todayKey = dayKey(today);
  const yesterdayKey = dayKey(addDays(today, -1));
  let cursor = days.has(todayKey)
    ? today
    : days.has(yesterdayKey)
      ? addDays(today, -1)
      : null;

  let current = 0;
  while (cursor && days.has(dayKey(cursor))) {
    current += 1;
    cursor = addDays(cursor, -1);
  }

  return { current, best };
}

export function parseLegacyArtists(
  artistStr: string,
  primaryArtistId?: string,
): StatsArtistMeta[] {
  const raw = (artistStr || "").trim();
  if (!raw) return [{ id: primaryArtistId ?? "", name: "Без исполнителя" }];
  const parts = raw
    .split(/\s*,\s*/)
    .map((s) => s.trim())
    .filter(Boolean);
  if (!parts.length) return [{ id: primaryArtistId ?? "", name: raw }];
  return parts.map((name, i) => ({
    id: i === 0 ? (primaryArtistId ?? "") : "",
    name,
  }));
}

export function migrateLegacyEvents(
  legacy: LegacyPlayEvent[],
): { events: PlayEventV2[]; tracks: Record<string, StatsTrackMeta> } {
  const events: PlayEventV2[] = [];
  const tracks: Record<string, StatsTrackMeta> = {};

  for (let i = 0; i < legacy.length; i++) {
    const item = legacy[i];
    if (!item || !item.id || !item.at) continue;
    const sec = Number.isFinite(item.seconds) ? Math.max(0, item.seconds) : 0;
    if (sec <= 0) continue;

    const endMs = Math.round(item.at + sec * 1000);
    const sid = `legacy-${item.at}-${item.id}-${i}`;
    events.push({
      sid,
      tid: item.id,
      at: item.at,
      end: endMs,
      sec: Math.round(sec * 10) / 10,
      dur: null,
      src: "legacy",
      fin: false,
      days: splitByLocalDay(item.at, endMs, sec),
    });

    const parsedArtists = parseLegacyArtists(item.artist, item.artistId);
    const prev = tracks[item.id];
    if (!prev) {
      tracks[item.id] = {
        id: item.id,
        title: item.title || "Без названия",
        artists: parsedArtists,
        albumId: item.albumId ?? null,
        albumTitle: null,
        cover: item.cover ?? null,
        durationMs: null,
      };
    } else {
      if (!prev.cover && item.cover) prev.cover = item.cover;
      if (!prev.albumId && item.albumId) prev.albumId = item.albumId;
      if (
        prev.artists.length < parsedArtists.length ||
        (!prev.artists[0]?.id && parsedArtists[0]?.id)
      ) {
        prev.artists = parsedArtists;
      }
    }
  }

  // Second pass: backfill artist IDs onto split collaboration entries when known.
  const idByNorm = new Map<string, string>();
  for (const meta of Object.values(tracks)) {
    for (const a of meta.artists) {
      const norm = a.name.trim().toLowerCase();
      if (a.id && norm && !idByNorm.has(norm)) idByNorm.set(norm, a.id);
    }
  }
  for (const meta of Object.values(tracks)) {
    for (const a of meta.artists) {
      if (!a.id) {
        const known = idByNorm.get(a.name.trim().toLowerCase());
        if (known) a.id = known;
      }
    }
  }

  return { events, tracks };
}

export function formatDurationCompact(seconds: number): string {
  const s = Math.max(0, Math.round(seconds));
  if (s < 60) return `${s} с`;
  const mins = Math.round(s / 60);
  if (mins < 60) return `${mins} мин`;
  const h = Math.floor(mins / 60);
  const m = mins % 60;
  return m > 0 ? `${h} ч ${m} мин` : `${h} ч`;
}

export function formatHoursLabel(seconds: number): string {
  const hours = Math.round((Math.max(0, seconds) / 3600) * 10) / 10;
  return String(hours);
}

export function formatDateTimeShort(ms: number): string {
  const d = new Date(ms);
  const hh = String(d.getHours()).padStart(2, "0");
  const mm = String(d.getMinutes()).padStart(2, "0");
  return `${shortDayLabel(dayKey(d))} ${hh}:${mm}`;
}
