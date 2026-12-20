<script setup lang="ts">
import { ref } from "vue";
import { useAuthStore } from "@/stores/auth";
import { usePlayerStore } from "@/stores/player";
import { api } from "@/api/client";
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
const open = ref(false);

async function load(id?: string) {
  const uid = auth.profile?.uid;
  if (!uid || busy.value) return;
  busy.value = true;
  selected.value = undefined;
  try {
    if (id) {
      const queue = await api.deviceQueue<RemoteQueue>(uid, { action: "read", id });
      selected.value = restoreQueue(queue);
    } else {
      const list = await api.deviceQueue<{ queues: QueueItem[] }>(uid, { action: "list" });
      queues.value = list.queues.slice().sort((a, b) => Date.parse(b.modified) - Date.parse(a.modified));
    }
  } catch (error) {
    console.warn("Не удалось загрузить очередь устройства", error);
    if (!queues.value) open.value = false;
  } finally {
    busy.value = false;
  }
}
</script>

<template>
  <button class="devices" aria-label="Очереди устройств" title="Очереди устройств" :aria-expanded="open">
    <Icon name="ph:devices" :size="19" />
    <q-menu v-model="open" anchor="bottom right" self="top right" :offset="[0, 8]" @before-show="load()"
      class="!rounded-[var(--radius-card)] !bg-[var(--surface-2)] p-2">
      <section class="w-72 max-w-full text-[13px] text-[color:var(--fg)]">
        <div class="flex items-center justify-between px-3 py-2 font-semibold">
          Очереди устройств
          <q-spinner v-if="busy" />
          <button v-else aria-label="Обновить очереди" @click="load()"><Icon name="ph:arrows-clockwise" :size="16" /></button>
        </div>
        <p v-if="!busy && !queues?.length" class="m-0 px-3 py-2 text-[color:var(--fg-dim)]">Нет сохранённых очередей</p>
        <button v-for="queue in queues" :key="queue.id" :disabled="busy" @click="load(queue.id)"
          class="block w-full rounded-[var(--radius-control)] px-3 py-2 text-left hover:bg-[var(--hover)]">
          <span class="block truncate">{{ queue.context?.description || "Очередь" }}</span>
          <span class="text-xs text-[color:var(--fg-dim)]">{{ new Date(queue.modified).toLocaleString() }}</span>
        </button>
        <button v-if="selected" v-close-popup class="flex w-full items-center gap-2 px-3 py-2 text-[color:var(--accent)]"
          @click="player.playQueue(selected.tracks, selected.index)">
          <Icon name="ph:play-fill" :size="16" />
          <span class="min-w-0 flex-1 truncate text-left">{{ selected.tracks[selected.index].title }}</span>
          {{ selected.index + 1 }} / {{ selected.tracks.length }}
        </button>
      </section>
    </q-menu>
  </button>
</template>

<style scoped>
.devices {
  display: grid; place-items: center; width: 36px; height: 36px; border: 1px solid var(--line);
  border-radius: var(--radius-control); color: var(--fg-dim); background: transparent; cursor: pointer;
}
.devices:hover, .devices[aria-expanded=true] { color: var(--fg); background: var(--hover); }
</style>
