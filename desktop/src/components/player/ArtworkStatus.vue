<script setup lang="ts">
import { animatedArtwork } from "@/lib/motion";
</script>

<template>
  <span v-if="animatedArtwork" class="art-status" title="Анимированная обложка включена">
    <Icon name="ph:sparkle" :size="15" />
    <span>Анимированная обложка</span>
    <q-tooltip>Анимированная обложка включена</q-tooltip>
  </span>
</template>

<style scoped>
.art-status {
  display: inline-flex;
  align-items: center;
  gap: 6px;
  flex-shrink: 0;
  color: rgb(255 255 255 / 80%);
  font-size: 12px;
  line-height: 1.4;
  margin-right: 10px;
}
.art-status :deep(svg) { color: var(--accent); }
@media (max-width: 1080px) {
  .art-status > span { display: none; }
}
</style>
