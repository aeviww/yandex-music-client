<template>
  <div class="player-setup">
    <button class="detail" v-if="advanced" @click="advanced = false">
      <Icon name="ph:caret-left" :size="16" />Варианты плеера
    </button>
    <PlayerEditor v-if="advanced" inline />
    <template v-else>
      <button
        v-for="(size, i) in playerSizes"
        :key="size.playerHeight"
        class="preset"
        :aria-pressed="selected(size)"
        @click="choose(size)"
      >
        <span
          class="mini"
          aria-hidden="true"
          :style="{
            '--h': size.playerHeight * 0.42 + 'px',
            '--art': size.playerCoverSize * 0.42 + 'px',
            '--gap': size.playerGap + 'px',
          }"
        >
          <i class="art"></i><i class="track"></i>
          <Icon name="ph:skip-back-fill" :size="11" />
          <Icon name="ph:play-circle" :size="18" />
          <Icon name="ph:skip-forward-fill" :size="11" />
          <i class="volume"></i>
        </span>
        <span>{{ labels[i] }}</span>
        <Icon v-if="selected(size)" name="ph:check" :size="17" />
      </button>
      <button class="detail" @click="advanced = true">
        Настроить вид и кнопки <Icon name="ph:caret-right" :size="16" />
      </button>
    </template>
  </div>
</template>
<script setup lang="ts">
import { ref } from "vue";
import PlayerEditor from "./player/PlayerEditor.vue";
import { useUiStore } from "@/stores/ui";
import { playerSizes } from "@/stores/ui/playerSizes";
const ui = useUiStore();
const advanced = ref(false);
const labels = ["Компактный", "Классический", "Крупный"];
type Size = (typeof playerSizes)[number];
function selected(size: Size) {
  return (
    size.playerHeight === ui.settings.playerHeight &&
    size.playerGap === ui.settings.playerGap &&
    size.playerCoverSize === ui.settings.playerCoverSize
  );
}
function choose(size: Size) {
  Object.assign(ui.settings, size);
  ui.apply();
}
</script>
<style scoped>
.player-setup {
  display: grid;
  gap: 8px;
  grid-template-columns: minmax(0, 1fr);
}
.preset,
.detail {
  display: flex;
  align-items: center;
  gap: 12px;
  text-align: left;
  background: none;
  color: var(--fg);
  cursor: pointer;
  border: 1px solid transparent;
  border-radius: 12px;
  padding: 8px 10px;
  font-size: 14px;
  font-weight: 550;
  transition:
    background 0.18s,
    border-color 0.18s;
}
.preset:hover,
.detail:hover {
  background: var(--hover);
}
.preset[aria-pressed="true"] {
  background: color-mix(in srgb, var(--accent) 9%, transparent);
  border-color: color-mix(in srgb, var(--accent) 45%, transparent);
}
.preset > svg {
  margin-left: auto;
  color: var(--accent);
}
.mini {
  width: 44%;
  height: var(--h);
  display: flex;
  align-items: center;
  gap: var(--gap);
  padding: 4px 6px;
  background: var(--bg);
  border-radius: 6px;
  color: var(--fg-dim);
}
.mini svg {
  flex: none;
}
.art {
  height: var(--art);
  aspect-ratio: 1;
  background: linear-gradient(150deg, var(--accent), var(--surface-2));
  border-radius: 4px;
}
.track,
.volume {
  height: 3px;
  background: currentColor;
  opacity: 0.6;
  border-radius: 3px;
  flex: 1;
}
.volume {
  background: var(--accent);
}
.detail {
  justify-content: space-between;
  color: var(--fg-dim);
  font-weight: 500;
}
.detail:first-child {
  justify-content: start;
}
@media (max-height: 680px) {
  .preset,
  .detail {
    padding-block: 5px;
  }
  .player-setup {
    gap: 5px;
  }
}
.player-setup :deep(.dimensions) {
  grid-template-columns: minmax(0, 1fr);
  gap: 0;
}
.player-setup :deep(.dimensions > div:last-child) {
  grid-column: 1;
  flex-direction: column;
}
.player-setup :deep(.dimensions label) {
  margin-bottom: 14px;
}
.player-setup :deep([role="switch"]) {
  padding-inline: 0;
  min-height: 36px;
}
</style>
