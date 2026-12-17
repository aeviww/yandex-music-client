<template>
  <button
    v-if="player.queue.length"
    type="button"
    aria-label="Сохранить очередь в приватный плейлист"
    :disabled="library.savingQueue"
    class="inline-flex items-center justify-center size-8 border-0 rounded-[var(--radius-control)] bg-transparent text-[color:var(--fg-dim)] transition-colors hover:bg-[var(--hover)] hover:text-[color:var(--fg)] disabled:opacity-50"
    @click.stop="library.saveQueue(player.queue)"
  >
    <q-spinner v-if="library.savingQueue" size="15px" />
    <Icon v-else name="mingcute:classify-add-line" :size="16" />
    <q-tooltip>Сохранить очередь в приватный плейлист</q-tooltip>
  </button>
</template>

<script setup lang="ts">
import { useLibraryStore } from "@/stores/library";
import { usePlayerStore } from "@/stores/player/index";

const player = usePlayerStore();
const library = useLibraryStore();
</script>
