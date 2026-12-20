<script setup lang="ts">
import { computed } from "vue";
import type { Track } from "@/api/types";
import { useLibraryStore } from "@/stores/library";

const props = defineProps<{ kind: number; tracks: Track[] }>();
const library = useLibraryStore();
const matches = computed(() => {
  const ids = new Set(props.tracks.map(track => track.id));
  return library.visiblePlaylists
    .filter(item => item.kind !== props.kind)
    .map(item => {
      const other = new Set(library.membership[item.kind] ?? []);
      const shared = [...other].filter(id => ids.has(id)).length;
      return { item, shared, score: shared / (ids.size + other.size - shared || 1) };
    })
    .filter(row => row.shared)
    .sort((a, b) => b.score - a.score)
    .slice(0, 10);
});
</script>

<template>
  <button class="mr-3 text-xs normal-case tracking-normal text-[color:var(--accent)]" @click="library.loadMembership()">
    Похожие плейлисты
    <q-menu class="p-4">
      <div class="mb-2 font-semibold">В твоей коллекции</div>
      <q-spinner v-if="library.membershipLoading" />
      <p v-else-if="!matches.length">Нет общих треков</p>
      <router-link v-for="{ item, shared } in matches" :key="item.kind" v-close-popup
        class="block py-2 hover:text-[color:var(--accent)]" :to="'/playlists/' + item.kind">
        {{ item.title }} · совпадений: {{ shared }}
      </router-link>
    </q-menu>
  </button>
</template>
