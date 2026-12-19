<template>
  <SettingsSection
    id="settings-equalizer"
    title="Эквалайзер"
    icon="ph:equalizer"
  >
    <EqualizerPanel />
  </SettingsSection>
</template>

<script setup lang="ts">
import EqualizerPanel from "@/components/settings/EqualizerPanel.vue";
import SettingsSection from "@/components/settings/SettingsSection.vue";
</script>
