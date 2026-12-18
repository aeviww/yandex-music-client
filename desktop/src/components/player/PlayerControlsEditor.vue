<template>
  <div class="grid min-w-0 auto-rows-min gap-x-6 gap-y-1 [grid-template-columns:repeat(auto-fit,minmax(min(100%,285px),1fr))]">
    <div v-for="button in playerButtonCatalog" :key="button.id" class="flex h-9 min-w-0 items-center gap-1.5 text-xs">
      <Icon :name="button.icon" :size="15" class="shrink-0 text-[color:var(--fg-dim)]" />
      <span class="min-w-0 flex-1 truncate" :title="button.label">{{ button.label }}</span>
      <button v-for="step in steps" :key="step" type="button" class="grid size-6 shrink-0 place-items-center rounded-[var(--radius-control)] border-0 bg-transparent enabled:hover:bg-[var(--hover)] disabled:opacity-25"
        :aria-label="button.label + (step < 0 ? ' левее' : ' правее')" :disabled="!canMove(button.id, step)" @click="move(button.id, step)">
        <Icon :name="step < 0 ? 'mingcute:left-line' : 'mingcute:right-line'" :size="14" />
      </button>
      <select class="h-7 w-24 shrink-0 rounded-[var(--radius-control)] border border-solid border-[color:var(--line)] bg-[var(--surface-2)] px-1.5 text-xs text-[color:var(--fg)] focus-visible:border-[color:var(--accent)] disabled:opacity-60"
        :aria-label="'Расположение кнопки «' + button.label + '»'" :value="ui.playerZone(button.id)" :disabled="button.id === 'play'"
        @change="ui.setPlayerZone(button.id, ($event.target as HTMLSelectElement).value as PlayerZone)">
        <option value="left">Слева</option>
        <option value="center">По центру</option>
        <option value="right">Справа</option>
        <option value="off">Скрыть</option>
      </select>
    </div>
  </div>
</template>

<script setup lang="ts">
import { useUiStore } from "@/stores/ui";
import { playerButtonCatalog, type PlayerButtonId, type PlayerZone } from "@/stores/ui/playerButtons";

const ui = useUiStore();
const steps = [-1, 1];
function canMove(id: PlayerButtonId, step: number) {
  const zone = ui.playerZone(id);
  if (zone === "off") return false;
  const order = ui.playerZoneButtons(zone);
  return !!order[order.indexOf(id) + step];
}
function move(id: PlayerButtonId, step: number) {
  const zone = ui.playerZone(id);
  ui.movePlayerButton(id, zone, ui.playerZoneButtons(zone).indexOf(id) + step);
}
</script>
