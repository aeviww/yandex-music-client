<template>
  <span class="inline-flex h-[1em] items-center gap-[0.26em] align-middle" aria-hidden="true">
    <i
      v-for="n in 3"
      :key="n"
      :data-level="Math.min(1, Math.max(0, progressValue * 3 - n + 1))"
      class="size-[0.32em] rounded-full bg-white [--f:attr(data-level_number,0)] opacity-[calc(0.24_+_0.76_*_var(--f))] [transform:scale(calc(0.7_+_0.3_*_var(--f)))]"
      :class="[
        motion && 'motion-safe:transition-[opacity,transform]',
        motion && progressValue >= 1
          ? '!opacity-0 motion-safe:![transform:translateY(-0.24em)_scale(0.2)] duration-[320ms] ease-in [&:nth-child(2)]:delay-100 [&:nth-child(3)]:delay-200'
          : 'duration-150',
      ]"
    />
  </span>
</template>

<script setup lang="ts">
import { computed } from "vue";

const props = defineProps<{ progress?: () => number; motion: boolean }>();
const progressValue = computed(() => Math.min(1, (props.progress?.() ?? 0) / 100));
</script>
