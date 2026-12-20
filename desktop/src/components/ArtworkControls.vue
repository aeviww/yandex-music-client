<script setup lang="ts">
import { animatedArtwork } from "@/lib/motion";
import AppearanceFile from "@/components/AppearanceFile.vue";
import SettingToggle from "@/components/settings/SettingToggle.vue";
</script>

<template>
  <AppearanceFile asset="marker" label="Картинка или GIF на шкале трека" />
  <SettingToggle v-model="animatedArtwork" label="Анимированные обложки"
    description="Видео на фоне плеера и текста песни. Если видео нет, фон плавно движется." />
</template>
