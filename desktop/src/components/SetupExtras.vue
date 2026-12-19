<template>
  <div class="extra-layout">
    <div class="chooser">
      <h1>Прочее</h1>

      <div class="sections" role="group" aria-label="Дополнительные настройки">
        <button
          v-for="(item, i) in items"
          :key="item.title"
          :aria-pressed="active === i"
          @click="active = i"
        >
          <Icon :name="item.icon" :size="19" />{{ item.title }}
        </button>
      </div>
    </div>
    <div class="content" :key="active">
      <EqualizerSection v-if="active === 0" />
      <GeniusSection v-else-if="active === 1" setup-mode />
      <DiscordSection v-else-if="active === 2" setup-mode />
      <HotkeysSection v-else />
    </div>
  </div>
</template>
<script setup lang="ts">
import { ref } from "vue";
import EqualizerSection from "./settings/sections/EqualizerSection.vue";
import GeniusSection from "./settings/sections/GeniusSection.vue";
import DiscordSection from "./settings/sections/DiscordSection.vue";
import HotkeysSection from "./settings/sections/HotkeysSection.vue";
const active = ref(0);
const items = [
  { title: "Эквалайзер", icon: "ph:equalizer" },
  { title: "Genius", icon: "ph:music-note" },
  { title: "Discord", icon: "simple-icons:discord" },
  { title: "Горячие клавиши", icon: "ph:keyboard" },
];
</script>
<style scoped>
.extra-layout {
  display: grid;
  grid-template-columns: minmax(190px, 24%) minmax(0, 1fr);
  gap: clamp(22px, 3vw, 50px);
  align-items: start;
}
.chooser {
  position: sticky;
  top: 0;
}
h1 {
  font-size: clamp(28px, 3vw, 44px);
  line-height: 1.15;
  letter-spacing: -0.03em;
  font-weight: 650;
  margin: 0 0 20px;
}
p {
  margin: 0 0 24px;
  color: var(--fg-dim);
  line-height: 1.5;
  font-size: 14px;
}
.sections {
  display: grid;
  gap: 4px;
}
.sections button {
  display: flex;
  align-items: center;
  gap: 12px;
  padding: 13px 12px;
  border-radius: 10px;
  font: inherit;
  color: var(--fg-dim);
  background: transparent;
  text-align: left;
  transition:
    background 0.16s,
    color 0.16s;
}
.extra-layout :deep(button) {
  cursor: pointer;
}
.sections button:hover {
  background: var(--hover);
  color: var(--fg);
}
.sections button[aria-pressed="true"] {
  color: var(--fg);
  background: var(--surface-2);
}
.sections [aria-pressed="true"] svg {
  color: var(--accent);
}
.content {
  min-width: 0;
  animation: open 0.22s ease-out;
}
@keyframes open {
  from {
    opacity: 0;
    transform: translateY(4px);
  }
}
@media (max-width: 870px) {
  .extra-layout {
    grid-template-columns: minmax(0, 1fr);
    gap: 20px;
  }
  .chooser {
    position: static;
  }
  h1 {
    font-size: 24px;
  }
  p {
    display: none;
  }
  .sections {
    display: flex;
    flex-wrap: wrap;
  }
  .sections button {
    padding: 9px;
    font-size: 13px;
    gap: 6px;
  }
}
</style>
