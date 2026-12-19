<template>
  <div v-if="ui.settings.lyricsHighlight === 'karaoke'" class="my-3 divide-y divide-solid divide-white/10 [&>*]:border-x-0 [&>*]:border-b-0">
    <div class="flex items-center justify-between gap-2 py-2 text-xs">
      <span class="opacity-70">Подсветка</span>
      <FilterSelect :options="options" :model-value="selected" @update:model-value="choose" />
    </div>
    <div v-if="motion" class="flex items-center justify-between gap-2 py-2 text-xs">
      <span class="opacity-70">Смена строк</span>
      <FilterSelect :options="transitions" :model-value="ui.settings.lyricsLineEffect" @update:model-value="changeEffect" />
    </div>
  </div>
</template>

<script setup lang="ts">
import { computed } from "vue";
import FilterSelect from "@/components/common/FilterSelect.vue";
import { useUiStore } from "@/stores/ui/index";

const ui = useUiStore();
const motion = computed(() => ui.settings.animations && ui.settings.lyricsMotion);
const options = computed(() => [
  { value: "line", label: "Вся строка" },
  { value: "fill", label: "По словам" },
  ...(motion.value ? [
    { value: "drop", label: "Падение" },
    { value: "wave", label: "Волна" },
  ] : []),
]);
const selected = computed(() => !ui.settings.lyricsKaraokeWord ? "line"
  : motion.value ? ui.settings.lyricsWordEffect : "fill");
const transitions = [
  { value: "spring", label: "Пружина" },
  { value: "slide", label: "Сдвиг" },
  { value: "fade", label: "Плавно" },
];

function changeEffect(value: string) {
  if (value === "spring" || value === "slide" || value === "fade") ui.set("lyricsLineEffect", value);
}

function choose(id: string) {
  if (id === "drop" || id === "wave" || id === "fill") ui.settings.lyricsWordEffect = id;
  ui.set("lyricsKaraokeWord", id !== "line");
}
</script>
