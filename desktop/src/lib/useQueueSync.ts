import { ref, watch } from "vue";
import { useAuthStore } from "@/stores/auth";
import { usePlayerStore } from "@/stores/player";
import { api } from "@/api/client";
import { syncQueue } from "./syncSettings";
import { queueSnapshot } from "./queueSnapshot";

export const queueError = ref(false);

export function useQueueSync() {
  const auth = useAuthStore();
  const player = usePlayerStore();
  let previous: { uid: number, key: string, id: string } | undefined;
  let pending = Promise.resolve();

  watch(() => {
    const uid = auth.profile?.uid;
    if (!syncQueue.value || !uid || !player.isPlaying) return null;
    const snapshot = queueSnapshot(player.queue, player.index);
    return snapshot && { uid, ...snapshot };
  }, (snapshot, _, cleanup) => {
    if (!snapshot) return;
    let active = true;
    const timer = setTimeout(() => {
      pending = pending.then(async () => {
        if (!active) return;
        const { uid, tracks, index } = snapshot;
        const key = JSON.stringify(tracks);
        if (previous?.uid === uid && previous.key === key && previous.id) {
          const id = previous.id;
          previous = undefined;
          await api.deviceQueue(uid, { action: "position", id, index });
          previous = { uid, key, id };
        } else {
          const result = await api.deviceQueue<string | { id: string }>(uid, {
            action: "publish", tracks, index, modified: new Date().toISOString(),
          });
          previous = { uid, key, id: typeof result === "string" ? result : result.id };
        }
        queueError.value = false;
      }).catch(() => { queueError.value = true; });
    }, 900);
    cleanup(() => {
      active = false;
      clearTimeout(timer);
    });
  }, { immediate: true });
}
