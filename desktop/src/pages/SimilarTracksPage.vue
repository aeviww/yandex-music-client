<script setup lang="ts">
import { ref, onMounted } from "vue";
import { api } from "@/api/client";
import type { Track } from "@/api/types";
import TrackList from "@/components/TrackList.vue";
import { usePlayerStore } from "@/stores/player/index";

const props = defineProps<{ id: string }>();
const tracks = ref<Track[]>([]);
const player = usePlayerStore();
const message = ref("Загружаем…");
onMounted(async () => {
  try {
    tracks.value = await api.similarTracks(props.id);
    message.value = "Похожих треков не нашлось";
  } catch {
    message.value = "Не удалось загрузить похожие треки";
  }
});
</script>

<template>
  <q-page class="p-[var(--page-padding)]">
    <h1 class="text-2xl font-semibold">Похожие треки</h1>
    <template v-if="tracks.length">
      <button class="action-button my-3" @click="player.playQueue(tracks, 0)">Слушать все</button>
      <TrackList class="max-h-[60vh]" :tracks="tracks" />
    </template>
    <p v-else>{{ message }}</p>
  </q-page>
</template>
