import { convertFileSrc, invoke } from '@tauri-apps/api/core';
import { watch } from 'vue';
import type { Stream } from '@/api/types';
import { pushRelay, relayIsHost, relayView } from './relay';

export type MediaPayload =
  | { kind: 'media-request'; trackId: string }
  | { kind: 'media-ready'; trackId: string; to: number; id?: string; error?: string };

type Pending = { resolve: (stream: Stream) => void; reject: (e: Error) => void; timer: ReturnType<typeof setTimeout> };
const pending = new Map<string, Pending>();
const uploads = new Map<string, { at: number; work: Promise<string> }>();
const downloads = new Map<string, Promise<Stream>>();
let usedRoomAudio = false;
let preloadId: string | null = null;
function session(): string {
  const s = relayView.value;
  return `${s.connected}/${s.address}/${s.room}/${s.selfId}/${s.host}`;
}
watch(session, () => {
  for (const p of pending.values()) { clearTimeout(p.timer); p.reject(new Error('Комната изменилась')); }
  pending.clear(); uploads.clear(); downloads.clear();
  usedRoomAudio = false; preloadId = null;
}, { flush: 'sync' });

export function cachedRoomStream(trackId: string): Promise<Stream> | undefined {
  return relayView.value.connected && !relayIsHost.value ? downloads.get(trackId) : undefined;
}

// Only prefetch after this guest has needed room audio. Keep background loading
// separate from player.loading, so it never pauses the current track.
export function prefetchRoomTrack(trackId: string | null): void {
  if (!usedRoomAudio || !trackId || trackId.startsWith('local:') || preloadId === trackId) return;
  preloadId = trackId;
  void requestRoomStream(trackId).catch(() => {
    // Playback can retry a failed prefetch when the track becomes current.
  });
}

export function requestRoomStream(trackId: string): Promise<Stream> {
  if (!relayView.value.connected || relayIsHost.value) return Promise.reject(new Error('Нет подключения к комнате'));
  usedRoomAudio = true;
  const cached = downloads.get(trackId);
  if (cached) return cached;
  const work = new Promise<Stream>((resolve, reject) => {
    const previous = pending.get(trackId);
    if (previous) { clearTimeout(previous.timer); previous.reject(new Error('Загрузка трека заменена')); }
    const timer = setTimeout(() => {
      pending.delete(trackId); reject(new Error('Хост не передал аудио. Проверьте, что клиент хоста и сервер обновлены.'));
    }, 360_000);
    pending.set(trackId, { resolve, reject, timer });
    void pushRelay({ kind: 'media-request', trackId }).then((sent) => {
      if (!sent && pending.get(trackId)?.timer === timer) {
        clearTimeout(timer); pending.delete(trackId); reject(new Error('Не удалось запросить аудио у хоста'));
      }
    });
  });
  downloads.set(trackId, work);
  // Match the backend's three temporary-file slots: current, next and previous.
  while (downloads.size > 3) downloads.delete(downloads.keys().next().value!);
  void work.catch(() => { if (downloads.get(trackId) === work) downloads.delete(trackId); });
  return work;
}

export async function receiveRoomMedia(from: number, payload: MediaPayload, currentId: string | null, nextId: string | null = null): Promise<void> {
  const status = relayView.value;
  const before = session();
  if (payload.kind === 'media-request') {
    if (!relayIsHost.value || from === status.selfId || !status.peers.some(p => p.id === from)) return;
    if (typeof payload.trackId !== 'string' || (payload.trackId !== currentId && payload.trackId !== nextId)) return;
    const key = `${before}/${payload.trackId}`;
    let upload = uploads.get(key);
    if (!upload || Date.now() - upload.at > 30 * 60_000) {
      upload = { at: Date.now(), work: invoke<string>('together_media_upload', { id: payload.trackId }) };
      uploads.set(key, upload);
      while (uploads.size > 3) uploads.delete(uploads.keys().next().value!);
    }
    let reply: MediaPayload;
    try {
      const id = await upload.work;
      reply = { kind: 'media-ready', trackId: payload.trackId, to: from, id };
    } catch (error) {
      uploads.delete(key);
      reply = { kind: 'media-ready', trackId: payload.trackId, to: from, error: String(error) };
    }
    if (session() === before && relayIsHost.value) await pushRelay(reply);
    return;
  }
  if (from !== status.host || payload.to !== status.selfId || relayIsHost.value) return;
  const p = pending.get(payload.trackId);
  if (!p) return;
  pending.delete(payload.trackId);
  try {
    if (payload.error || !payload.id) throw new Error(payload.error || 'Хост не передал ID аудио');
    const path = await invoke<string>('together_media_download', { id: payload.id });
    if (session() !== before) throw new Error('Комната изменилась');
    p.resolve({ track_id: payload.trackId, url: convertFileSrc(path), codec: 'mp3', bitrate: 0, source: 'room-cache' });
  } catch (error) {
    p.reject(error instanceof Error ? error : new Error(String(error)));
  } finally { clearTimeout(p.timer); }
}
