import { ref, watch } from "vue";
import { useAuthStore } from "@/stores/auth";
import { usePlayerStore } from "@/stores/player";
import { api } from "@/api/client";
import { queueSnapshot } from "./queueSnapshot";

export const queueError = ref(false);

export function useQueueSync() {
  const auth = useAuthStore();
  const player = usePlayerStore();
  let pending = Promise.resolve();

  watch(() => {
    const uid = auth.profile?.uid;
    if (!uid || !player.isPlaying) return null;
    const snapshot = queueSnapshot(player.queue, player.index);
    return snapshot && { uid, ...snapshot };
  }, (snapshot, _, cleanup) => {
    if (!snapshot) return;
    let active = true;
    const timer = setTimeout(() => {
      pending = pending.then(async () => {
        if (!active) return;
        const { uid, tracks, index } = snapshot;
        await api.deviceQueue(uid, {
          action: "publish", tracks, index, modified: new Date().toISOString(),
        });
        queueError.value = false;
      }).catch(() => { queueError.value = true; });
    }, 900);
    cleanup(() => {
      active = false;
      clearTimeout(timer);
    });
  }, { immediate: true });
}
