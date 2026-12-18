<template>
  <canvas ref="canvas" class="absolute inset-0 block w-full h-full pointer-events-none" aria-hidden="true" />
</template>

<script setup lang="ts">
import { onBeforeUnmount, onMounted, ref, watch } from "vue";
import { audio, currentMetrics, frequencyData } from "@/lib/audio";
import { artworkPalette, cachedPalette, fallbackPalette, type AmbientPalette } from "@/lib/artworkPalette";

type Rgb = [number, number, number];
const props = withDefaults(defineProps<{ artwork?: string | null; playing?: boolean }>(), {
  artwork: null,
  playing: false,
});
const emit = defineEmits<{ palette: [value: AmbientPalette] }>();

const canvas = ref<HTMLCanvasElement | null>(null);
const spectrumColors: Rgb[] = [[82, 72, 255], [240, 52, 164], [255, 133, 52]];
let pixels: ImageData | undefined;
let mids = 0;
let air = 0;
let impulse = 0;

const hexToRgb = (hex: string): Rgb => {
  const value = hex.replace("#", "");
  return [
    parseInt(value.slice(0, 2), 16) || 0,
    parseInt(value.slice(2, 4), 16) || 0,
    parseInt(value.slice(4, 6), 16) || 0,
  ];
};
let target = cachedPalette(props.artwork)?.map(hexToRgb) ?? spectrumColors;
const colors = target.map(color => [...color] as Rgb);
let paletteRequest = 0;
let frame = 0;
let previous = 0;
let phase = 0;
let energy = 0;
let kick = 0;
let baseline = 0;
let lastLow = 0;
let lastBeat = -1000;
let width = 0;
let height = 0;
let visible = true;
let observer: ResizeObserver | undefined;
let intersection: IntersectionObserver | undefined;
let motionObserver: MutationObserver | undefined;
let motion: MediaQueryList | undefined;

watch(
  () => props.artwork,
  async (url) => {
    const request = ++paletteRequest;
    const palette = await artworkPalette(url);
    if (request !== paletteRequest) return;
    target = palette.join() === fallbackPalette.join() ? spectrumColors : palette.map(hexToRgb);
    emit("palette", palette);
    wake();
  },
  { immediate: true },
);

function glow(distance: number, spread: number) {
  const d = distance / spread;
  return 0.68 / (1 + d * d) + 0.32 / (1 + 16 * d * d);
}

function paint(ctx: CanvasRenderingContext2D) {
  if (!pixels || pixels.width !== width || pixels.height !== height) {
    pixels = ctx.createImageData(width, height);
  }
  const data = pixels.data;
  const left = colors[0]!, middle = colors[1]!, right = colors[2]!;
  const t = phase;
  const swell = 0.16 + energy * 0.07 + kick * 0.065;
  for (let x = 0; x < width; x++) {
    const u = x / (width - 1);
    const edge = Math.sin(Math.PI * u);
    const twist = 11 * u + 1.4 * Math.sin(6 * u - t) + t;
    const flow = 0.47 + 0.06 * Math.sin(9 * u - t * 1.3);
    const a = flow + swell * Math.cos(twist);
    const b = flow - swell * Math.sin(twist * 0.84 + 1.2 + mids * 0.6);
    const c = flow + swell * Math.sin(13 * u - t + Math.cos(twist) * 0.8);
    const spread = 0.085 + 0.046 * Math.cos(twist - t * 1.6) + energy * 0.036 + kick * 0.03;
    const mix = Math.min(1, Math.max(0, u + 0.13 * Math.sin(twist * 0.75)));
    const center = (u - 0.5) * 5;
    for (let y = 0, i = x * 4; y < height; y++, i += width * 4) {
      const v = y / (height - 1);
      const blue = glow(v - a, spread) * (1 - mix);
      const pink = glow(v - b, 0.18 - spread * 0.58) * (0.62 + mids * 0.28);
      const gold = glow(v - c, spread * 0.78) * mix;
      const light = blue + pink + gold + 0.001;
      const dy = (v - 0.5) * 5;
      const dim = 1 - 0.8 / (1 + center * center + dy * dy);
      const fade = Math.min(1, edge * 2.4, v * 6, (1 - v) * 6);
      const gain = (1.34 + air * 0.4 + kick * 0.22) / light;
      data[i] = (left[0] * blue + middle[0] * pink + right[0] * gold) * gain;
      data[i + 1] = (left[1] * blue + middle[1] * pink + right[1] * gold) * gain;
      data[i + 2] = (left[2] * blue + middle[2] * pink + right[2] * gold) * gain;
      data[i + 3] = 255 * fade * dim * Math.min(1, light * (1.42 + kick * 0.45));
    }
  }
  ctx.putImageData(pixels, 0, 0);
}

function average(data: Uint8Array | null, start: number, end: number) {
  if (!data) return 0;
  let sum = 0;
  for (let i = start; i < end; i++) sum += data[i] ?? 0;
  return sum / ((end - start) * 255);
}

function render(now: number) {
  frame = 0;
  if (!visible || document.hidden) return;
  const ctx = canvas.value?.getContext("2d");
  if (!ctx || !width || !height) return;
  if (previous && now - previous < (props.playing ? 15 : 48)) {
    frame = requestAnimationFrame(render);
    return;
  }
  const dt = Math.min((now - previous) / 1000 || 0.016, 0.08);
  previous = now;

  const reduced = Boolean(
    motion?.matches || document.documentElement.dataset.motion === "off",
  );
  const running = props.playing && !audio.paused && !reduced;
  const spectrum = running ? frequencyData() : null;
  const low = average(spectrum, 1, 9);
  const level = running ? Math.min(1, currentMetrics().rms * 4) : 0;
  mids += (average(spectrum, 10, 90) - mids) * (1 - Math.exp(-dt * 6));
  air += (average(spectrum, 100, 440) - air) * (1 - Math.exp(-dt * 9));

  baseline += (low - baseline) * (1 - Math.exp(-dt * 1.7));
  if (
    running
    && low > 0.1
    && low > baseline * 1.16 + 0.02
    && low - lastLow > 0.015
    && now - lastBeat > 240
  ) {
    impulse = Math.max(impulse, Math.min(1, (low - baseline) * 3.4 + level * 0.3));
    lastBeat = now;
  }
  lastLow = low;
  impulse *= Math.exp(-dt * 6);
  kick += (impulse - kick) * (1 - Math.exp(-dt * 22));
  energy += (low * 0.65 + level * 0.35 - energy) * (1 - Math.exp(-dt * 5));
  if (!reduced) phase += dt * (0.29 + energy * 0.86 + kick * 1.6 + mids * 0.5);

  let settling = false;
  const blend = reduced ? 1 : 1 - Math.exp(-dt * 2.4);
  for (let i = 0; i < colors.length; i++) {
    const color = colors[i]!;
    for (let j = 0; j < 3; j++) {
      const next = target[i]![j]!;
      const delta = next - color[j]!;
      if (!reduced && Math.abs(delta) > 0.4) {
        color[j] = color[j]! + delta * blend;
        settling = true;
      } else {
        color[j] = next;
      }
    }
  }

  paint(ctx);
  if (settling || (!reduced && (props.playing || energy > 0.003 || kick > 0.003))) {
    frame = requestAnimationFrame(render);
  }
}

function wake() {
  if (!frame && canvas.value) {
    previous = 0;
    frame = requestAnimationFrame(render);
  }
}

watch(() => props.playing, wake);

function visibility() {
  if (document.hidden) {
    cancelAnimationFrame(frame);
    frame = 0;
  } else {
    wake();
  }
}

onMounted(() => {
  motion = matchMedia("(prefers-reduced-motion: reduce)");
  motion.addEventListener("change", wake);

  observer = new ResizeObserver((entries) => {
    const box = entries[0]?.contentRect;
    if (!box || !canvas.value) return;
    if (!box.width || !box.height) return;
    width = Math.max(2, Math.round(Math.min(384, box.width * 0.45)));
    height = Math.max(2, Math.round(Math.min(144, box.height * 0.45)));
    canvas.value.width = width;
    canvas.value.height = height;
    wake();
  });
  observer.observe(canvas.value!);

  intersection = new IntersectionObserver((entries) => {
    visible = Boolean(entries.at(-1)?.isIntersecting);
    if (!visible) {
      cancelAnimationFrame(frame);
      frame = 0;
    } else {
      wake();
    }
  });
  intersection.observe(canvas.value!);

  motionObserver = new MutationObserver(wake);
  motionObserver.observe(document.documentElement, { attributes: true, attributeFilter: ["data-motion"] });
  document.addEventListener("visibilitychange", visibility);
  wake();
});

onBeforeUnmount(() => {
  paletteRequest++;
  pixels = undefined;
  cancelAnimationFrame(frame);
  observer?.disconnect();
  intersection?.disconnect();
  motionObserver?.disconnect();
  motion?.removeEventListener("change", wake);
  document.removeEventListener("visibilitychange", visibility);
});
</script>
