const PREFIX = "mashiro.cache.";
let account: number | null = null;

export function setCacheAccount(uid: number | null): void {
  if (account === uid) return;
  account = uid;
  MEMORY.clear();
}

const MEMORY_LIMIT = 8;
const MAX_CACHE_CHARS = 1_500_000;
const MEMORY = new Map<string, { data: unknown; size: number }>();

function remember(key: string, data: unknown, size: number): void {
  MEMORY.delete(key);
  MEMORY.set(key, { data, size });
  let total = 0;
  for (const entry of MEMORY.values()) total += entry.size;
  while (MEMORY.size > 1 && (MEMORY.size > MEMORY_LIMIT || total > MAX_CACHE_CHARS)) {
    const oldest = MEMORY.keys().next().value;
    if (oldest === undefined) break;
    total -= MEMORY.get(oldest)!.size;
    MEMORY.delete(oldest);
  }
}

interface Entry<T> {
  at: number;
  data: T;
}

function storageKey(key: string): string {
  return `${PREFIX}${account ?? "guest"}.${key}`;
}

export function readCache<T>(key: string): T | null {
  const cached = MEMORY.get(key);
  if (cached) {
    MEMORY.delete(key);
    MEMORY.set(key, cached);
    return cached.data as T;
  }
  try {
    const raw = localStorage.getItem(storageKey(key));
    if (!raw) return null;
    const entry = JSON.parse(raw) as Entry<T>;
    if (raw.length <= MAX_CACHE_CHARS) remember(key, entry.data, raw.length);
    return entry.data;
  } catch {
    return null;
  }
}

export function cachedAt(key: string): number | null {
  try {
    const raw = localStorage.getItem(storageKey(key));
    if (!raw) return null;
    return (JSON.parse(raw) as Entry<unknown>).at ?? null;
  } catch {
    return null;
  }
}

export function writeCache<T>(key: string, data: T): void {
  const raw = JSON.stringify({ at: Date.now(), data } satisfies Entry<T>);
  MEMORY.delete(key);
  if (raw.length <= MAX_CACHE_CHARS) remember(key, data, raw.length);
  try {
    localStorage.setItem(storageKey(key), raw);
  } catch {
    pruneCache();
    try {
      localStorage.setItem(storageKey(key), raw);
    } catch {
      remember(key, data, raw.length);
    }
  }
}

export function dropCache(key: string): void {
  MEMORY.delete(key);
  try {
    localStorage.removeItem(storageKey(key));
  } catch {}
}

export function clearCache(): void {
  MEMORY.clear();
  try {
    for (const key of Object.keys(localStorage)) {
      if (key.startsWith(PREFIX)) localStorage.removeItem(key);
    }
  } catch {}
}

export function releaseMemoryCache(): void {
  MEMORY.clear();
}

export function cacheSizeKb(): number {
  let total = 0;
  try {
    for (const key of Object.keys(localStorage)) {
      if (!key.startsWith(PREFIX)) continue;
      total += (localStorage.getItem(key) || "").length;
    }
  } catch {
    return 0;
  }
  return Math.round(total / 1024);
}

function pruneCache(): void {
  try {
    const entries = Object.keys(localStorage)
      .filter((key) => key.startsWith(PREFIX))
      .map((key) => {
        let at = 0;
        try {
          at = (JSON.parse(localStorage.getItem(key) || "{}") as Entry<unknown>)
            .at;
        } catch {
          at = 0;
        }
        return { key, at };
      })
      .sort((a, b) => a.at - b.at);
    for (const entry of entries.slice(0, Math.ceil(entries.length / 3))) {
      localStorage.removeItem(entry.key);
    }
  } catch {}
}

export interface SwrOptions<T> {
  onData: (data: T, source: "cache" | "network") => void;
  onError?: (error: unknown) => void;
  onSettled?: () => void;
  maxAge?: number;
  force?: boolean;
}

export async function swr<T>(
  key: string,
  fetcher: () => Promise<T>,
  options: SwrOptions<T>,
): Promise<void> {
  const uid = account;
  const cached = readCache<T>(key);
  if (!options.force && cached !== null) options.onData(cached, "cache");

  const age = !options.force && cached !== null && options.maxAge ? cachedAt(key) : null;
  if (
    options.maxAge &&
    age &&
    Date.now() - age < options.maxAge
  ) {
    options.onSettled?.();
    return;
  }

  try {
    const fresh = await fetcher();
    if (account !== uid) return;
    const changed =
      Boolean(options.force) ||
      cached === null ||
      JSON.stringify(fresh) !== JSON.stringify(cached);
    writeCache(key, fresh);
    if (changed) options.onData(fresh, "network");
  } catch (error) {
    if (account === uid) options.onError?.(error);
  } finally {
    if (account === uid) options.onSettled?.();
  }
}
