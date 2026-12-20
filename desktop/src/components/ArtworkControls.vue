<script setup lang="ts">
import AppearanceFile from "@/components/AppearanceFile.vue";
import { markers, selectedMarker, selectMarker } from "@/lib/markers";
import { assets } from "@/lib/appearanceFiles";
</script>

<template>
  <div>
    <AppearanceFile asset="marker" label="Картинка на шкале трека" @change="selectMarker('file')" />
    <div class="markers" role="group" aria-label="Картинка на шкале трека">
      <button :aria-pressed="selectedMarker === 'none' || (selectedMarker === 'file' && !assets.marker)"
        title="Без картинки" aria-label="Без картинки" @click="selectMarker('none')">
        <Icon name="ph:prohibit" :size="18" />
      </button>
      <button v-for="marker in markers" :key="marker.id" :title="marker.name" :aria-label="marker.name"
        :aria-pressed="selectedMarker === marker.id" @click="selectMarker(marker.id)">
        <img :src="'/markers/' + marker.id + '.svg'" alt="" />
      </button>
      <button v-if="assets.marker" aria-label="Моя картинка" title="Моя картинка"
        :aria-pressed="selectedMarker === 'file'" @click="selectMarker('file')">
        <img :src="assets.marker" alt="" />
      </button>
    </div>
  </div>
</template>

<style scoped>
.markers { display: flex; gap: 8px; flex-wrap: wrap; padding: 0 20px 16px; }
.markers button {
  display: grid;
  place-items: center;
  width: 46px;
  height: 42px;
  background: var(--surface-2);
  color: var(--fg-dim);
  border: 1px solid var(--line);
  border-radius: var(--radius-control);
  cursor: pointer;
}
.markers button:hover { background: var(--hover); }
.markers button[aria-pressed=true] {
  border-color: var(--accent);
  background: color-mix(in srgb, var(--accent) 10%, transparent);
  color: var(--accent);
}
.markers img { width: 28px; height: 28px; object-fit: contain; }
</style>
