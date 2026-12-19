<template>
  <div class="providers">
    <button
      v-for="item in providerOrder"
      :key="item"
      type="button"
      :aria-pressed="enabled.includes(item)"
      @click="toggle(item)"
    >
      <span class="mark"
        ><Icon
          v-if="enabled.includes(item)"
          name="mingcute:check-line"
          :size="16"
      /></span>
      {{ ORIGIN_LABEL[item] }}
      <small v-if="item === 'genius' && !genius.ready">Нужен ключ Genius</small>
      <small
        v-else-if="(mode ?? settings.mode) === 'isolate' && item !== 'yandex'"
        >Заблокирован изоляцией</small
      >
    </button>
  </div>
</template>
<script setup lang="ts">
import { computed } from "vue";
import { useUiStore } from "@/stores/ui";
import { useGeniusStore } from "@/stores/genius";
import { usePlayerStore } from "@/stores/player/index";
import { settings } from "@/lib/network";
import {
  providerOrder,
  ORIGIN_LABEL,
  type LyricsOrigin,
} from "@/lib/lyricsSource";
defineProps<{ mode?: string }>();
const ui = useUiStore(),
  genius = useGeniusStore();
const enabled = computed(() => ui.settings.lyricsProviders);
function toggle(item: LyricsOrigin) {
  const next = providerOrder.filter((id) =>
    id === item ? !enabled.value.includes(id) : enabled.value.includes(id),
  );
  if (
    ui.settings.lyricsSource !== "auto" &&
    !next.includes(ui.settings.lyricsSource)
  )
    ui.set("lyricsSource", "auto");
  ui.set("lyricsProviders", next);
  const player = usePlayerStore();
  player.lyricsRequest++;
  player.lyricsPick = null;
  player.lyrics = null;
  player.lyricsOrigin = null;
  player.lyricsLoading = false;
  player.lyricsError = next.length ? null : "Все источники текста отключены";
  player.clearTranslation();
}
</script>
<style scoped>
.providers {
  display: grid;
  gap: 8px;
  width: 100%;
}
.providers button {
  display: flex;
  align-items: center;
  gap: 14px;
  padding: 15px 18px;
  font: inherit;
  font-weight: 600;
  border: 1px solid var(--line);
  border-radius: 16px;
  background: var(--surface);
  color: var(--fg-dim);
  cursor: pointer;
  transition:
    background 0.22s,
    border-color 0.22s;
}
.providers [aria-pressed="true"] {
  color: var(--fg);
  border-color: color-mix(in srgb, var(--accent) 38%, var(--line));
  background: color-mix(in srgb, var(--accent) 7%, var(--surface));
}
.providers button:hover {
  border-color: var(--accent);
}
.mark {
  display: grid;
  place-items: center;
  width: 22px;
  height: 22px;
  border: 1px solid var(--line);
  border-radius: 7px;
  transition: background 0.2s;
}
[aria-pressed="true"] .mark {
  background: var(--accent);
  color: var(--on-accent);
}
small {
  margin-left: auto;
  font-weight: 400;
  color: var(--fg-dim);
}
</style>
