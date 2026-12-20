<script setup lang="ts">
import { onMounted, onUnmounted } from "vue";
import { useTrackPins } from "@/stores/trackPins";
import TrackList from "@/components/TrackList.vue";

const pins = useTrackPins();
const reload = () => pins.refresh();
onMounted(() => {
  void reload();
  window.addEventListener("focus", reload);
});
onUnmounted(() => window.removeEventListener("focus", reload));
</script>

<template>
  <section v-if="pins.tracks.length || pins.error" class="mt-5 space-y-2">
    <h2 class="font-semibold">Закреплённые треки</h2>
    <button v-if="pins.error" @click="reload">Не удалось обновить. Повторить</button>
    <TrackList :tracks="pins.tracks" class="max-h-64" />
  </section>
</template>
