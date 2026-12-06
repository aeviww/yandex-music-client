<template>
  <canvas ref="canvas" class="wave-backdrop" aria-hidden="true" />
</template>

<script setup lang="ts">
import { onBeforeUnmount, onMounted, ref, watch } from "vue";
import { audio, currentMetrics, frequencyData } from "@/lib/audio";
import { artworkPalette, fallbackPalette, type AmbientPalette } from "@/lib/artworkPalette";

type Rgb = [number, number, number];
type Band = {
  base: number;
  amp: number;
  amp2: number;
  thickness: number;
  freq: number;
  freq2: number;
  speed: number;
  offset: number;
  color: number;
  alpha: number;
};

const props = withDefaults(defineProps<{ artwork?: string | null; playing?: boolean }>(), {
  artwork: null,
  playing: false,
});
const emit = defineEmits<{ palette: [value: AmbientPalette] }>();

const canvas = ref<HTMLCanvasElement | null>(null);
const BANDS: Band[] = [
  { base: 0.58, amp: 0.048, amp2: 0.018, thickness: 0.075, freq: 1.05, freq2: 2.15, speed: 0.34, offset: 0.0, color: 0, alpha: 0.3 },
  { base: 0.66, amp: 0.068, amp2: 0.026, thickness: 0.11, freq: 0.82, freq2: 1.62, speed: -0.23, offset: 1.9, color: 1, alpha: 0.23 },
  { base: 0.5, amp: 0.036, amp2: 0.015, thickness: 0.048, freq: 1.4, freq2: 2.8, speed: 0.46, offset: 3.4, color: 2, alpha: 0.34 },
  { base: 0.73, amp: 0.052, amp2: 0.02, thickness: 0.145, freq: 0.62, freq2: 1.28, speed: 0.16, offset: 5.0, color: 0, alpha: 0.15 },
];

const hexToRgb = (hex: string): Rgb => {
  const value = hex.replace("#", "");
  return [
    parseInt(value.slice(0, 2), 16) || 0,
    parseInt(value.slice(2, 4), 16) || 0,
    parseInt(value.slice(4, 6), 16) || 0,
  ];
};
const lift = (color: Rgb, amount: number): Rgb => [
  Math.min(255, Math.round(color[0] + amount)),
  Math.min(255, Math.round(color[1] + amount)),
  Math.min(255, Math.round(color[2] + amount)),
];
const rgba = (color: Rgb, alpha: number) =>
  `rgba(${color[0]},${color[1]},${color[2]},${Math.max(0, Math.min(1, alpha)).toFixed(3)})`;

let colors: Rgb[] = fallbackPalette.map(hexToRgb);
let target: Rgb[] = fallbackPalette.map(hexToRgb);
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
    target = palette.map(hexToRgb);
    emit("palette", palette);
    wake();
  },
  { immediate: true },
);

function bandPath(ctx: CanvasRenderingContext2D, band: Band, thicknessScale: number, boost: number) {
  const w = width;
  const h = height;
  const steps = 72;
  const shift = phase * band.speed + band.offset;
  const amp = (band.amp + energy * 0.022 + kick * 0.014) * h * boost;
  const amp2 = band.amp2 * h;
  const thickness = band.thickness * h * thicknessScale * (1 + energy * 0.22 + kick * 0.16);
  const curve = (x: number) =>
    h * band.base
    + Math.sin(x * band.freq * Math.PI * 2 + shift) * amp
    + Math.sin(x * band.freq2 * Math.PI * 2 - shift * 0.7 + band.offset) * amp2
    + Math.cos(x * 1.3 * Math.PI * 2 + shift * 0.4) * amp * 0.25;
  const thicknessAt = (x: number) =>
    thickness * (0.62 + 0.38 * Math.sin(x * 2.4 * Math.PI * 2 + shift * 1.2));

  ctx.beginPath();
  for (let step = 0; step <= steps; step++) {
    const x = step / steps;
    const y = curve(x);
    if (step === 0) ctx.moveTo(x * w, y);
    else ctx.lineTo(x * w, y);
  }
  for (let step = steps; step >= 0; step--) {
    const x = step / steps;
    ctx.lineTo(x * w, curve(x) + thicknessAt(x));
  }
  ctx.closePath();
}

function paint(ctx: CanvasRenderingContext2D) {
  const w = width;
  const h = height;
  ctx.clearRect(0, 0, w, h);
  ctx.globalCompositeOperation = "source-over";

  const glow = ctx.createRadialGradient(w * 0.5, h * 0.56, 0, w * 0.5, h * 0.56, Math.max(w, h) * 0.72);
  glow.addColorStop(0, rgba(lift(colors[0]!, 10), 0.2));
  glow.addColorStop(0.45, rgba(lift(colors[1]!, 16), 0.08));
  glow.addColorStop(1, rgba(colors[2]!, 0));
  ctx.fillStyle = glow;
  ctx.fillRect(0, 0, w, h);

  ctx.globalCompositeOperation = "lighter";
  const boost = 1 + energy * 0.32 + kick * 0.42;
  for (const band of BANDS) {
    const base = colors[band.color % colors.length]!;
    const second = colors[(band.color + 1) % colors.length]!;
    const third = colors[(band.color + 2) % colors.length]!;
    const gradient = ctx.createLinearGradient(0, 0, w, 0);
    gradient.addColorStop(0, rgba(base, 0));
    gradient.addColorStop(0.16, rgba(lift(base, 22), band.alpha));
    gradient.addColorStop(0.46, rgba(lift(second, 38), band.alpha * 1.2));
    gradient.addColorStop(0.72, rgba(lift(third, 24), band.alpha * 0.92));
    gradient.addColorStop(1, rgba(base, 0));

    ctx.fillStyle = gradient;
    bandPath(ctx, band, 2.2, boost);
    ctx.fill();
    bandPath(ctx, band, 0.58, boost);
    ctx.fill();
  }
  ctx.globalCompositeOperation = "source-over";
}

function render(now: number) {
  frame = 0;
  if (!visible || document.hidden) return;
  const ctx = canvas.value?.getContext("2d");
  if (!ctx || !width || !height) return;
  if (now - previous < 26) {
    frame = requestAnimationFrame(render);
    return;
  }
  const dt = Math.min((now - previous) / 1000 || 0.016, 0.08);
  previous = now;

  const reduced = Boolean(
    motion?.matches || document.documentElement.classList.contains("no-motion"),
  );
  const running = props.playing && !audio.paused && !reduced;
  let low = 0;
  let level = 0;
  if (running) {
    const spectrum = frequencyData();
    if (spectrum) {
      for (let index = 1; index <= 8; index++) low += (spectrum[index] ?? 0) / (8 * 255);
      level = Math.min(1, currentMetrics().rms * 4);
    }
  }

  baseline += (low - baseline) * (1 - Math.exp(-dt * 1.7));
  if (
    running
    && low > 0.1
    && low > baseline * 1.16 + 0.02
    && low - lastLow > 0.015
    && now - lastBeat > 240
  ) {
    kick = Math.max(kick, Math.min(1, (low - baseline) * 3.4 + level * 0.3));
    lastBeat = now;
  }
  lastLow = low;
  kick *= Math.exp(-dt * 2.9);
  energy += (low - energy) * (1 - Math.exp(-dt * 4));
  if (!reduced) phase += dt * (0.16 + energy * 0.55 + kick * 0.18);

  let settling = false;
  colors = colors.map((color, index) =>
    color.map((value, channel) => {
      const next = target[index]?.[channel] ?? value;
      if (Math.abs(value - next) > 0.4) settling = true;
      return value + (next - value) * (1 - Math.exp(-dt * 1.1));
    }) as Rgb,
  );

  paint(ctx);
  if (!reduced || settling) frame = requestAnimationFrame(render);
}

function wake() {
  if (!frame && canvas.value) {
    previous = 0;
    frame = requestAnimationFrame(render);
  }
}

function visibility() {
  wake();
}

onMounted(() => {
  motion = matchMedia("(prefers-reduced-motion: reduce)");
  motion.addEventListener("change", wake);

  observer = new ResizeObserver((entries) => {
    const box = entries[0]?.contentRect;
    if (!box || !canvas.value) return;
    // Render below native resolution and let the browser smooth it up: this
    // produces the soft, wide light of the concept without costly canvas blur.
    const renderedWidth = Math.round(Math.min(1400, Math.max(480, box.width * 0.62)));
    width = Math.max(2, renderedWidth);
    height = Math.max(2, Math.round((box.height / Math.max(1, box.width)) * width));
    canvas.value.width = width;
    canvas.value.height = height;
    visible = box.width > 0 && box.height > 0;
    wake();
  });
  observer.observe(canvas.value!);

  intersection = new IntersectionObserver((entries) => {
    visible = Boolean(entries[0]?.isIntersecting);
    if (!visible) {
      cancelAnimationFrame(frame);
      frame = 0;
    } else {
      wake();
    }
  });
  intersection.observe(canvas.value!);

  motionObserver = new MutationObserver(wake);
  motionObserver.observe(document.documentElement, { attributes: true, attributeFilter: ["class"] });
  document.addEventListener("visibilitychange", visibility);
  wake();
});

onBeforeUnmount(() => {
  paletteRequest++;
  cancelAnimationFrame(frame);
  observer?.disconnect();
  intersection?.disconnect();
  motionObserver?.disconnect();
  motion?.removeEventListener("change", wake);
  document.removeEventListener("visibilitychange", visibility);
});
</script>

<style scoped>
.wave-backdrop {
  position: absolute;
  inset: 0;
  display: block;
  width: 100%;
  height: 100%;
  pointer-events: none;
}
</style>
