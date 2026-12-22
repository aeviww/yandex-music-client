export interface Clip {
  clipId: number | string;
  title: string;
  duration?: number;
  playerId?: string;
  trackIds?: (number | string)[];
  previewUrl?: string;
  thumbnail?: string;
  cover?: { uri?: string; videoUrl?: string };
}

export function normalizeClips(result: unknown): Clip[] {
  const rows = Array.isArray(result) ? result : (result as { items?: unknown[] })?.items;
  if (!Array.isArray(rows)) return [];
  const unique = new Map<string, Clip>();
  for (const row of rows) {
    const clip = row?.data?.clip ?? row?.clip ?? row;
    const clipId = clip?.clipId ?? clip?.id;
    if (!clipId) continue;
    const id = String(clipId);
    const previous = unique.get(id);
    if (previous?.playerId && !clip.playerId) continue;
    unique.set(id, {
      ...clip, clipId,
      previewUrl: clip.previewUrl || clip.cover?.videoUrl,
    });
  }
  return [...unique.values()];
}
