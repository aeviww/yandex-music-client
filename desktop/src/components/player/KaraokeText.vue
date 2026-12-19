<template>
  <span v-if="!ui.settings.lyricsKaraokeWord" :data-fill="progress() * 100" class="text-transparent bg-clip-text [--lp:calc(attr(data-fill_number,0)*1%)] [background-image:linear-gradient(90deg,white_var(--lp),rgba(255,255,255,0.52)_var(--lp))]">{{ text }}</span>
  <template v-else>
    <template v-for="(item, i) in frames" :key="i">
      <span
        :data-offset="item.offset"
        class="relative inline-block max-w-full align-baseline text-white/50 [transform:translateY(calc(attr(data-offset_number,0)*1em))] motion-reduce:!transform-none"
      >{{ item.word }}<span
        aria-hidden="true"
        :data-fill="item.fill"
        class="absolute inset-0 select-none text-white [clip-path:inset(0_calc(100%_-_attr(data-fill_number,0)*1%)_0_0)]"
      >{{ item.word }}</span></span>{{ item.space }}
    </template>
  </template>
</template>

<script setup lang="ts">
import { computed } from "vue";
import { wordFrame, wordTimeline } from "@/lib/karaoke";
import { useUiStore } from "@/stores/ui/index";

const props = defineProps<{ text: string; progress: () => number }>();
const ui = useUiStore();
const timeline = computed(() => wordTimeline(props.text));
const frames = computed(() => {
  const progress = props.progress();
  const s = ui.settings;
  const effect = s.animations && s.lyricsMotion ? s.lyricsWordEffect : "fill";
  return timeline.value.map(item => ({
    word: item.word,
    space: item.space,
    ...wordFrame(progress, item.start, item.end, effect),
  }));
});
</script>
