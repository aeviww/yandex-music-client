<template>
  <div v-if="ui.settings.lyricsHighlight === 'karaoke'" class="my-3">
    <div role="group" aria-label="Стиль караоке" class="grid grid-cols-2 gap-1">
      <button
        v-for="option in options"
        :key="option.id"
        type="button"
        :aria-pressed="selected === option.id"
        class="cursor-pointer rounded-lg border-0 bg-transparent px-2 py-2 text-xs font-medium text-inherit transition-colors hover:bg-current/10 aria-pressed:bg-[var(--accent)] aria-pressed:text-[color:var(--on-accent)]"
        @click="choose(option.id)"
      >{{ option.label }}</button>
    </div>
    <p class="m-0 mt-2 text-xs leading-relaxed opacity-70">
      {{ options.find(option => option.id === selected)?.hint }}
      <template v-if="selected !== 'line'">Время слов рассчитано по строкам.</template>
      <template v-if="moving && (!ui.settings.animations || !ui.settings.lyricsMotion)">Движение отключено в настройках анимации.</template>
    </p>
  </div>
</template>

<script setup lang="ts">
import { computed } from "vue";
import { useUiStore } from "@/stores/ui/index";

const ui = useUiStore();
const options = [
  { id: "line", label: "Строка", hint: "Подсветка плавно проходит по всей строке." },
  { id: "fill", label: "По словам", hint: "Слова подсвечиваются по очереди." },
  { id: "drop", label: "Падение", hint: "Каждое слово мягко опускается на строку." },
  { id: "wave", label: "Волна", hint: "Слова по очереди приподнимаются и возвращаются на место." },
] as const;
const selected = computed(() => ui.settings.lyricsKaraokeWord ? ui.settings.lyricsWordEffect : "line");
const moving = computed(() => selected.value === "wave" || selected.value === "drop");

function choose(id: typeof options[number]["id"]) {
  if (id !== "line") ui.settings.lyricsWordEffect = id;
  ui.set("lyricsKaraokeWord", id !== "line");
}
</script>
