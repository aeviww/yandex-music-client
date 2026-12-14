export const maxDelay = 30_000;

export function readDelay(id: string): number {
  try {
    const value = Number(localStorage.getItem("mashiro.lyricsDelay." + id));
    return Number.isInteger(value) && Math.abs(value) <= maxDelay ? value : 0;
  } catch {
    return 0;
  }
}

export function saveDelay(id: string, value: number) {
  const key = "mashiro.lyricsDelay." + id;
  if (value === 0) localStorage.removeItem(key);
  else localStorage.setItem(key, String(value));
}

// A positive delay means the lyrics appear later in the audio.
export function lyricTime(seconds: number, delay: number) {
  return seconds * 1000 - delay;
}

export function seekTime(ms: number, delay: number) {
  return Math.max(0, (ms + delay) / 1000);
}
