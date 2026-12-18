export type AmbientPalette = [string, string, string];
export const fallbackPalette: AmbientPalette = ["#bd613d", "#526f61", "#b99b62"];
const cache = new Map<string, AmbientPalette>();

const pending = new Map<string, Promise<AmbientPalette | null>>();

export function cachedPalette(url?: string | null): AmbientPalette | undefined {
  if (!url) return;
  const hit = cache.get(url);
  if (hit) {
    cache.delete(url);
    cache.set(url, hit);
  }
  return hit;
}

function loadPalette(url: string): Promise<AmbientPalette | null> {
  const hit = cachedPalette(url);
  if (hit) return Promise.resolve(hit);
  const existing = pending.get(url);
  if (existing) return existing;
  const task = extractPalette(url).finally(() => pending.delete(url));
  pending.set(url, task);
  return task;
}

export async function artworkPalette(url: string | null | undefined): Promise<AmbientPalette> {
  if (!url) return [...fallbackPalette];
  return (await loadPalette(url)) ?? [...fallbackPalette];
}

export async function artworkTint(url: string | null | undefined): Promise<string | null> {
  if (!url) return null;
  return (await loadPalette(url))?.[0] ?? null;
}

async function extractPalette(url: string): Promise<AmbientPalette | null> {
  try {
    const image = new Image();
    image.crossOrigin = "anonymous";
    image.referrerPolicy = "no-referrer";
    await new Promise<void>((resolve, reject) => {
      image.onload = () => resolve();
      image.onerror = reject;
      image.src = url;
    });
    const canvas = document.createElement("canvas");
    canvas.width = canvas.height = 40;
    const ctx = canvas.getContext("2d", { willReadFrequently: true });
    if (!ctx) return null;
    ctx.drawImage(image, 0, 0, 40, 40);
    const pixels = ctx.getImageData(0, 0, 40, 40).data;
    const buckets = new Map<number, { rgb: number[]; count: number; weight: number }>();
    for (let i = 0; i < pixels.length; i += 4) {
      const r = pixels[i]!, g = pixels[i + 1]!, b = pixels[i + 2]!;
      const max = Math.max(r, g, b), min = Math.min(r, g, b);
      if (pixels[i + 3]! < 128) continue;
      const key = (r >> 5) * 64 + (g >> 5) * 8 + (b >> 5);
      const bin = buckets.get(key) ?? { rgb: [0, 0, 0], count: 0, weight: 0 };
      bin.rgb[0]! += r; bin.rgb[1]! += g; bin.rgb[2]! += b;
      bin.count++;
      bin.weight += (max < 30 || min > 235 ? 0.025 : 0.35) + (max - min) / 255;
      buckets.set(key, bin);
    }
    const colors = [...buckets.values()].sort((a, b) => b.weight - a.weight)
      .map(bin => bin.rgb.map(v => Math.round(v / bin.count)));
    if (!colors.length) return null;
    const dominant = colors[0]!;
    const distance = (a: number[], b: number[]) => Math.hypot(...a.map((v, i) => v - b[i]!));
    const secondary = colors.find(c => distance(c, dominant) > 105) ?? dominant.map(v => Math.round(v * 0.65 + 65));
    const third = colors.find(c => distance(c, dominant) > 85 && distance(c, secondary) > 85)
      ?? dominant.map(v => Math.round(v * 0.72));
    const hex = (rgb: number[]) => "#" + rgb.map(v => v.toString(16).padStart(2, "0")).join("");
    const palette: AmbientPalette = [hex(dominant), hex(secondary), hex(third)];
    if (cache.size >= 80) cache.delete(cache.keys().next().value!);
    cache.set(url, palette);
    return palette;
  } catch {
    // Missing CORS headers, offline artwork, and decode failures must not affect playback.
    return null;
  }
}
