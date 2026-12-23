import { beforeEach, expect, mock, test } from 'bun:test';
import { computed, nextTick, ref } from 'vue';

const view = ref({ connected: true, address: 'wss://room.example/ws', room: 'room', selfId: 2, host: 1, peers: [{ id: 1 }, { id: 2 }, { id: 3 }] });
const send = mock(async (_payload: unknown) => true);
const invoke = mock(async (command: string, _args: unknown): Promise<string> => {
  return command === 'together_media_upload' ? 'a'.repeat(64) : '/tmp/room.mp3';
});
mock.module('@tauri-apps/api/core', () => ({ invoke, isTauri: () => false, convertFileSrc: (path: string) => `asset:${path}` }));
mock.module('../src/stores/together/relay', () => ({
  relayView: view,
  relayIsHost: computed(() => view.value.selfId === view.value.host),
  pushRelay: send,
}));
const { cachedRoomStream, prefetchRoomTrack, requestRoomStream, receiveRoomMedia } = await import('../src/stores/together/media');

beforeEach(async () => {
  view.value = { ...view.value, connected: true, selfId: 2, host: 1, room: String(Math.random()) };
  await nextTick();
  send.mockClear(); invoke.mockClear();
});

test('guest ignores forged responses and downloads audio only from the current host', async () => {
  const stream = requestRoomStream('uploaded-track');
  expect(send).toHaveBeenCalledWith({ kind: 'media-request', trackId: 'uploaded-track' });
  await receiveRoomMedia(3, { kind: 'media-ready', trackId: 'uploaded-track', to: 2, id: 'a'.repeat(64) }, null);
  expect(invoke).not.toHaveBeenCalled();
  await receiveRoomMedia(1, { kind: 'media-ready', trackId: 'uploaded-track', to: 2, id: 'a'.repeat(64) }, null);
  expect((await stream).url).toBe('asset:/tmp/room.mp3');
});

test('leaving the room cancels pending audio requests', async () => {
  const stream = requestRoomStream('uploaded-track');
  const failure = stream.catch(error => error);
  view.value.connected = false;
  await nextTick(); expect((await failure).message).toBe('Комната изменилась');
});

test('host uploads once for concurrent guests and refuses requests for other tracks', async () => {
  view.value.selfId = 1; await nextTick();
  await receiveRoomMedia(2, { kind: 'media-request', trackId: 'other-track' }, 'current-track');
  expect(invoke).not.toHaveBeenCalled();
  await Promise.all([2, 3].map(from => receiveRoomMedia(from, { kind: 'media-request', trackId: 'current-track' }, 'current-track')));
  expect(invoke).toHaveBeenCalledTimes(1);
  expect(send).toHaveBeenCalledTimes(2);
});

test('host upload failures reach the guest without requesting the guest account again', async () => {
  const stream = requestRoomStream('uploaded-track');
  const failure = stream.catch(error => error);
  await receiveRoomMedia(1, { kind: 'media-ready', trackId: 'uploaded-track', to: 2, error: 'cache full' }, null);
  expect((await failure).message).toBe('cache full');
  expect(invoke).not.toHaveBeenCalled();
});

test('prefetch downloads the next track once and playback reuses the completed file', async () => {
  prefetchRoomTrack('next');
  expect(send).not.toHaveBeenCalled();
  const current = requestRoomStream('current');
  await receiveRoomMedia(1, { kind: 'media-ready', trackId: 'current', to: 2, id: 'a'.repeat(64) }, null);
  await current;
  prefetchRoomTrack('next');
  prefetchRoomTrack('next');
  expect(send).toHaveBeenCalledTimes(2);
  await receiveRoomMedia(1, { kind: 'media-ready', trackId: 'next', to: 2, id: 'b'.repeat(64) }, null);
  const next = cachedRoomStream('next');
  expect(next).toBeDefined();
  expect((await next)!.source).toBe('room-cache');
  expect(await requestRoomStream('next')).toEqual(await next);
  expect(invoke).toHaveBeenCalledTimes(2);
  expect(send).toHaveBeenCalledTimes(2);
});

test('host accepts the next queued track for prefetch and shares the upload with later playback', async () => {
  view.value.selfId = 1; await nextTick();
  await receiveRoomMedia(2, { kind: 'media-request', trackId: 'next' }, 'current', 'next');
  await receiveRoomMedia(3, { kind: 'media-request', trackId: 'next' }, 'next', 'later');
  expect(invoke).toHaveBeenCalledTimes(1);
  expect(send).toHaveBeenCalledTimes(2);
});
