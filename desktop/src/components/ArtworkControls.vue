<script setup lang="ts">
import { animatedArtwork } from "@/lib/motion";
import AppearanceFile from "@/components/AppearanceFile.vue";
import SettingToggle from "@/components/settings/SettingToggle.vue";
</script>

<template>
  <AppearanceFile asset="marker" label="Картинка или GIF на шкале трека" />
  <SettingToggle v-model="animatedArtwork" label="Анимированные обложки"
    description="Показывать видео, если оно доступно в плеере и тексте песни." />
</template>
