<template>
  <div class="flex min-w-0 flex-wrap gap-1 rounded-[var(--radius-control)] bg-[var(--hover)] p-1" role="group" :aria-label="labels[kind]">
    <button v-for="(values, i) in choices[kind]" :key="i" type="button"
      :aria-pressed="selected(values)"
      :class="selected(values) ? '!bg-[var(--fg)] !text-[color:var(--bg)]' : 'bg-transparent text-[color:var(--fg-dim)] hover:text-[color:var(--fg)]'"
      class="min-h-7 flex-1 whitespace-nowrap rounded-[var(--radius-control)] border-0 px-2 text-xs font-medium transition-colors"
      @click="select(values)">
      {{ kind === 'sidebar' ? ['Узкая', 'Обычная', 'Широкая'][i] : ['Компактный', 'Обычный', 'Крупный'][i] }}
    </button>
  </div>
</template>

<script setup lang="ts">
import { useUiStore } from "@/stores/ui";

defineProps<{ kind: "player" | "mini" | "sidebar" }>();
const emit = defineEmits<{ change: [] }>();
const ui = useUiStore();
const labels = { player: "Размер плеера", mini: "Размер мини-плеера", sidebar: "Ширина панели" };
const choices = {
  player: [
    { playerHeight: 66, playerCoverSize: 44, playerGap: 4 },
    { playerHeight: 78, playerCoverSize: 48, playerGap: 6 },
    { playerHeight: 102, playerCoverSize: 78, playerGap: 8 },
  ],
  mini: [
    { miniWidth: 356, miniHeight: 132, miniCoverSize: 32, miniGap: 4 },
    { miniWidth: 396, miniHeight: 152, miniCoverSize: 38, miniGap: 6 },
    { miniWidth: 488, miniHeight: 184, miniCoverSize: 54, miniGap: 8 },
  ],
  sidebar: [{ sidebarWidth: 192 }, { sidebarWidth: 230 }, { sidebarWidth: 284 }],
};
function selected(values: Partial<typeof ui.settings>) {
  return Object.entries(values).every(([key, value]) => ui.settings[key as keyof typeof ui.settings] === value);
}
function select(values: Partial<typeof ui.settings>) {
  Object.assign(ui.settings, values);
  ui.apply();
  emit("change");
}
</script>
