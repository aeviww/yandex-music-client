<script setup lang="ts">
import { computed, ref, watch } from "vue";
import type { Track } from "@/api/types";
import { useLibraryStore } from "@/stores/library";

const props = defineProps<{ kind: number; tracks: Track[] }>();
const library = useLibraryStore();
const visible = ref(false);
function reveal(entry: IntersectionObserverEntry) {
  if (entry.isIntersecting) visible.value = true;
  return !entry.isIntersecting;
}
watch(() => visible.value && library.playlists.length, ready => {
  if (ready) void library.loadMembership();
});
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
  <section v-intersection="reveal" class="min-h-12 pt-6">
    <template v-if="visible && (matches.length || library.membershipLoading)">
      <h2 class="mb-3 text-[length:var(--section-title)] font-semibold leading-tight">Похожие плейлисты</h2>
      <q-spinner v-if="library.membershipLoading" />
      <div class="grid grid-cols-[repeat(auto-fill,minmax(140px,1fr))] gap-4">
        <router-link v-for="{ item } in matches" :key="item.kind" class="min-w-0 hover:text-[color:var(--accent)]"
          :to="'/playlists/' + item.kind">
          <div class="grid aspect-square place-items-center overflow-hidden rounded-[var(--radius-card)] bg-[var(--surface)]">
            <img v-if="item.cover_url" :src="item.cover_url" class="h-full w-full object-cover" alt="" />
            <Icon v-else name="ph:playlist" :size="32" />
          </div>
          <span class="mt-2 block truncate text-sm font-medium">{{ item.title }}</span>
        </router-link>
      </div>
    </template>
  </section>
</template>
