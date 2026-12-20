<script setup lang="ts">
import { ref } from "vue";
import { useAuthStore } from "@/stores/auth";
import { usePlayerStore } from "@/stores/player";
import { api } from "@/api/client";
import { queueError } from "@/lib/useQueueSync";
import { restoreQueue, type RemoteQueue } from "@/lib/queueSnapshot";

interface QueueItem {
  id: string;
  modified: string;
  context?: { description?: string };
}

const auth = useAuthStore();
const player = usePlayerStore();
const queues = ref<QueueItem[]>();
const selected = ref<ReturnType<typeof restoreQueue>>();
const busy = ref(false);
const error = ref("");

async function load(id?: string) {
  const uid = auth.profile?.uid;
  if (!uid || busy.value) return;
  busy.value = true;
  selected.value = undefined;
  error.value = "";
  try {
    if (id) {
      const queue = await api.deviceQueue<RemoteQueue>(uid, { action: "read", id });
      selected.value = restoreQueue(queue);
    } else {
      const list = await api.deviceQueue<{ queues: QueueItem[] }>(uid, { action: "list" });
      queues.value = list.queues.slice().sort((a, b) => Date.parse(b.modified) - Date.parse(a.modified));
    }
  } catch {
    error.value = "Не удалось загрузить очередь. Проверьте подключение и доступность треков.";
  } finally {
    busy.value = false;
  }
}
</script>

<template>
  <section class="mt-4 space-y-2 text-sm">
    <button class="text-[color:var(--accent)]" :disabled="busy" @click="load()">
      {{ queues ? "Обновить очереди устройств" : "Очереди устройств" }}
    </button>
    <q-spinner v-if="busy" />
    <p v-if="queueError">Не удалось сохранить текущую очередь</p>
    <p v-if="error">{{ error }}</p>
    <p v-else-if="queues?.length === 0">Нет сохранённых очередей</p>
    <div v-if="queues?.length" class="flex gap-3">
      <button v-for="queue in queues" :key="queue.id" :disabled="busy"
        class="rounded-lg bg-[var(--surface)] px-3 py-2" @click="load(queue.id)">
        {{ queue.context?.description || "Очередь" }} · {{ new Date(queue.modified).toLocaleString() }}
      </button>
    </div>
    <div v-if="selected" class="flex items-center gap-3">
      <span>{{ selected.tracks[selected.index].title }} · {{ selected.index + 1 }} из {{ selected.tracks.length }}</span>
      <button class="text-[color:var(--accent)]" @click="player.playQueue(selected.tracks, selected.index)">
        Продолжить с этого трека
      </button>
    </div>
  </section>
</template>
