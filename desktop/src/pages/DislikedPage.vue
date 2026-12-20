<script setup lang="ts">
import { useDislikedAlbums } from "@/lib/dislikedAlbums";
import { useSection } from "@/lib/useSection";
import type { Track } from "@/api/types";
import TrackList from "@/components/TrackList.vue";

const titles = { tracks: "Треки", artists: "Артисты", albums: "Альбомы" };
const props = defineProps<{ kind: keyof typeof titles }>();
const { albums } = useDislikedAlbums();
const tracks = props.kind === "tracks" ? useSection<Track[]>("dislikedTracks", () => "") : null;
const artists = props.kind === "artists"
  ? useSection<{ id: number, name: string }[]>("dislikedArtists", () => "") : null;
const request = tracks ?? artists;
</script>

<template>
  <q-page class="p-[var(--page-padding)]">
    <h1 class="mb-5 text-2xl font-semibold">Не нравится · {{ titles[kind] }}</h1>
    <q-spinner v-if="request?.loading.value" />
    <p v-else-if="request?.error.value">Не удалось загрузить данные Яндекс Музыки</p>
    <div v-else class="grid max-h-[65vh] gap-3 overflow-y-auto">
      <template v-if="kind === 'albums'">
        <p class="text-sm opacity-70">Список хранится на этом устройстве</p>
        <router-link v-for="(title, id) in albums" :key="id" :to="'/album/' + id">{{ title }}</router-link>
      </template>
      <p v-else-if="!request?.data.value?.length">Здесь пока пусто</p>
      <TrackList v-else-if="tracks" :tracks="tracks.data.value ?? []" class="max-h-[65vh]" />
      <template v-else>
        <router-link v-for="artist in artists?.data.value" :key="artist.id" :to="'/artist/' + artist.id">
          {{ artist.name }}
        </router-link>
      </template>
    </div>
  </q-page>
</template>
