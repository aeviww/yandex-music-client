<template>
  <div v-if="ui.settings.lyricsHighlight === 'karaoke'" class="my-3 space-y-2">
    <div class="text-xs opacity-70">Подсветка</div>
    <div role="group" aria-label="Стиль караоке" class="grid grid-cols-2 gap-1">
      <button
        v-for="option in options"
        :key="option.id"
        type="button"
        :aria-pressed="selected === option.id"
        class="cursor-pointer rounded-lg border-0 bg-transparent px-2 py-2 text-xs font-medium text-inherit transition-colors hover:bg-white/10 aria-pressed:bg-[var(--accent)] aria-pressed:text-[color:var(--on-accent)]"
        @click="choose(option.id)"
      >{{ option.label }}</button>
    </div>
    <template v-if="ui.settings.animations && ui.settings.lyricsMotion">
      <div class="pt-1 text-xs opacity-70">Смена строк</div>
      <div role="group" aria-label="Смена строк" class="grid grid-cols-3 gap-1">
        <button
          v-for="option in transitions"
          :key="option.id"
          type="button"
          :aria-pressed="ui.settings.lyricsLineEffect === option.id"
          class="cursor-pointer rounded-lg border-0 bg-transparent px-1 py-2 text-xs font-medium text-inherit transition-colors hover:bg-white/10 aria-pressed:bg-[var(--accent)] aria-pressed:text-[color:var(--on-accent)]"
          @click="ui.set('lyricsLineEffect', option.id)"
        >{{ option.label }}</button>
      </div>
    </template>
  </div>
</template>

<script setup lang="ts">
import { computed } from "vue";
import { useUiStore } from "@/stores/ui/index";

const ui = useUiStore();
const options = [
  { id: "line", label: "Строка" },
  { id: "fill", label: "По словам" },
  { id: "drop", label: "Падение" },
  { id: "wave", label: "Волна" },
] as const;
const selected = computed(() => ui.settings.lyricsKaraokeWord ? ui.settings.lyricsWordEffect : "line");
const transitions = [
  { id: "spring", label: "Пружина" },
  { id: "slide", label: "Сдвиг" },
  { id: "fade", label: "Плавно" },
] as const;

function choose(id: typeof options[number]["id"]) {
  if (id !== "line") ui.settings.lyricsWordEffect = id;
  ui.set("lyricsKaraokeWord", id !== "line");
}
</script>
