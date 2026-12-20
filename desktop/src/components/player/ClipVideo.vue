<script setup lang="ts">
import { proxyStream } from "@/lib/stream";
import { ref, watch } from "vue";
import type { VideoSource } from "@/lib/clips";

const props = defineProps<{ source: VideoSource; time?: number; playing?: boolean }>();
const emit = defineEmits<{ failed: []; ready: [] }>();
const video = ref<HTMLVideoElement>();

function sync() {
  const el = video.value;
  if (!el || el.readyState < 1 || props.time === undefined) return;
  if (Math.abs(el.currentTime - props.time) > 0.8) el.currentTime = props.time;
  if (!props.playing) el.pause();
  else if (el.paused) void el.play().catch(() => {});
}

watch(() => [props.time, props.playing], sync);
watch([video, () => props.source], async ([el, source], _, cleanup) => {
  if (!el) return;
  let active = true;
  let destroy: (() => void) | undefined;
  cleanup(() => {
    active = false;
    destroy?.();
    el.pause();
    el.removeAttribute("src");
    el.load();
  });
  if (source.format === "MP4") {
    el.src = source.url;
    return;
  }
  try {
    const { default: Hls } = await import("hls.js");
    if (!active) return;
    if (!Hls.isSupported()) {
      if (el.canPlayType("application/vnd.apple.mpegurl")) el.src = source.url;
      else emit("failed");
      return;
    }
    const hls = new Hls({ maxBufferLength: 20 });
    destroy = () => hls.destroy();
    hls.on(Hls.Events.ERROR, (_, err) => {
      if (active && err.fatal) emit("failed");
    });
    hls.loadSource(proxyStream(source.url));
    hls.attachMedia(el);
  } catch {
    if (active) emit("failed");
  }
});
</script>

<template>
  <video ref="video" playsinline :controls="time === undefined" :muted="time !== undefined"
    :autoplay="time === undefined || playing" @loadedmetadata="sync" @playing="emit('ready')" @error="emit('failed')" />
</template>
