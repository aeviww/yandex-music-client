<script setup lang="ts">
import { computed } from "vue";
import { useSection } from "@/lib/useSection";
import { useLibraryStore } from "@/stores/library";

interface Entity {
  id: string | number;
  name?: string;
  title?: string;
  album?: Entity;
  artist?: Entity;
}
const props = defineProps<{ kind: string }>();
const library = useLibraryStore();
const albums = props.kind === "albums";
const section = albums ? "likedAlbums" : "likedArtists";
const { data, loading, error } = useSection<Entity[]>(section, () => props.kind);
const items = computed(() => {
  const unique = new Map<string, string>();
  if (albums) {
    for (const album of library.sortedLikedAlbums) unique.set(album.id, album.title);
  }
  if (Array.isArray(data.value)) {
    for (const entry of data.value) {
      const item = entry.album ?? entry.artist ?? entry;
      if (item.id) unique.set(String(item.id), item.title || item.name || String(item.id));
    }
  }
  return [...unique];
});
</script>

<template>
  <q-page class="p-[var(--page-padding)]">
    <h1 class="mb-5 text-2xl font-semibold">Мне нравится · {{ albums ? 'Альбомы' : 'Артисты' }}</h1>
    <q-spinner v-if="loading" />
    <p v-else-if="error">Не удалось загрузить данные Яндекс Музыки</p>
    <p v-else-if="!items.length">Здесь пока пусто</p>
    <div class="grid max-h-[65vh] gap-2 overflow-y-auto">
      <router-link v-for="[id, name] in items" :key="id" class="rounded-lg bg-[var(--surface)] p-4 hover:bg-[var(--hover)]"
        :to="(albums ? '/album/' : '/artist/') + id">{{ name }}</router-link>
    </div>
  </q-page>
</template>
