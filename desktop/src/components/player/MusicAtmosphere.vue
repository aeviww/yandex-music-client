<template>
  <canvas ref="canvas" class="music-atmosphere" aria-hidden="true" />
</template>

<script setup lang="ts">
import { onMounted, onBeforeUnmount, ref, watch } from "vue";
import { audio, frequencyData, currentMetrics } from "@/lib/audio";
import { artworkPalette, fallbackPalette } from "@/lib/artworkPalette";

const props = withDefaults(defineProps<{ artwork?: string | null; playing?: boolean; reactive?: boolean }>(), { reactive: true });
const canvas = ref<HTMLCanvasElement | null>(null);
const rgb = (hex: string) => [1, 3, 5].map(i => parseInt(hex.slice(i, i + 2), 16));
let colors = fallbackPalette.map(rgb);
let target = fallbackPalette.map(rgb);
let request = 0, frame = 0, previous = 0, phase = 0, bass = 0, intensity = 0;
let width = 800, height = 500;
let observer: ResizeObserver | undefined;
let intersection: IntersectionObserver | undefined;
let motionObserver: MutationObserver | undefined;
let motion: MediaQueryList;
let visible = true;
let baseline = 0, lastLow = 0, lastBeat = -1000, kick = 0, clock = 0;
let pulses: Array<{ born: number; strength: number }> = [];

watch(() => props.artwork, async url => {
  const token = ++request;
  const palette = await artworkPalette(url);
  if (token === request) { target = palette.map(rgb); wake(); }
}, { immediate: true });

function render(now: number) {
  frame = 0;
  if (!visible || document.hidden) return;
  const ctx = canvas.value?.getContext("2d");
  if (!ctx) return;
  const dt = Math.min((now - previous) / 1000 || 0.016, 0.05);
  if (now - previous < 15) { frame = requestAnimationFrame(render); return; }
  previous = now;
  const reduced = motion?.matches || document.documentElement.classList.contains("no-motion");
  let low = 0, level = 0;
  // Read the existing playback graph only while actual audio is running.
  if (props.reactive && props.playing && !audio.paused && !reduced) {
    const spectrum = frequencyData();
    if (spectrum) {
      // FFT 2048: the first eight bins cover sub/bass on common sample rates.
      for (let i = 1; i <= 8; i++) low += (spectrum[i] ?? 0) / (8 * 255);
      level = Math.min(1, currentMetrics().rms * 4);
    }
  }
  // Adaptive onset detection, not a timer/BPM animation: sustained bass must not retrigger.
  const running = props.reactive && props.playing && !audio.paused && !reduced;
  clock += dt;
  baseline += (low - baseline) * (1 - Math.exp(-dt * 1.8));
  if (running && low > 0.12 && low > baseline * 1.14 + 0.025
    && low - lastLow > 0.018 && now - lastBeat > 210) {
    const strength = Math.min(1, (low - baseline) * 3.5 + level * 0.35);
    kick = Math.max(kick, strength);
    pulses.push({ born: clock, strength });
    if (pulses.length > 8) pulses.shift();
    lastBeat = now;
  }
  lastLow = low;
  kick *= Math.exp(-dt * 3.2);
  pulses = reduced ? [] : pulses.filter(pulse => clock - pulse.born < 2.8);
  bass += (low - bass) * (1 - Math.exp(-dt * (low > bass ? 24 : 4)));
  intensity += (level - intensity) * (1 - Math.exp(-dt * 5));
  if (!reduced && props.playing) phase += dt * (0.4 + intensity * 0.65 + kick * 0.6);
  let settling = false;
  colors = colors.map((color, i) => color.map((v, j) => {
    const next = target[i]![j]!;
    if (Math.abs(v - next) > 0.3) settling = true;
    return v + (next - v) * (1 - Math.exp(-dt * 0.85));
  }));
  ctx.clearRect(0, 0, width, height);
  ctx.globalCompositeOperation = "source-over";
  const size = Math.min(width * 0.32, height * 0.32);
  const cx = width / 2, cy = height / 2;
  // Broad travelling crests continue to unfurl after the initial kick.
  const contour = (angle: number, layer: number) => {
    let roll = 0;
    for (const pulse of pulses) {
      const age = clock - pulse.born;
      roll += Math.sin(angle * 3 - age * 5.5 + layer * 0.4)
        * pulse.strength * Math.exp(-age * 1.25) * 0.14;
    }
    return 1 + Math.sin(angle * 3 + phase + layer * 0.65) * (0.13 + bass * 0.1)
      + Math.cos(angle * 2 - phase * 0.8 + layer * 0.7) * 0.12
      + Math.sin(angle * 5 + phase * 0.6) * 0.035 + roll;
  };
  // A folded ribbon sculpture, rather than stacked opaque discs. The centre
  // stays open; each narrow fold carries the travelling impulse independently.
  for (let layer = 0; layer < 24; layer++) {
    const t = layer / 23;
    const blend = t * 2;
    const index = Math.min(1, Math.floor(blend));
    const mix = blend - index;
    const color = colors[index]!.map((v, channel) => v * (1 - mix) + colors[index + 1]![channel]! * mix);
    const tint = color.map(v => Math.min(255, Math.round(v * 0.9 + 28))).join(",");
    const radius = size * (1.12 - t * 0.67) * (1 + kick * 0.14 + bass * 0.09);
    const other = color.map(v => Math.min(255, Math.round(v * 0.65 + 65))).join(",");
    const gradient = ctx.createLinearGradient(cx - radius, cy - radius, cx + radius, cy + radius);
    gradient.addColorStop(0, `rgba(${tint},0.95)`);
    gradient.addColorStop(0.42, `rgba(${other},0.8)`);
    gradient.addColorStop(0.7, `rgba(${tint},0.32)`);
    gradient.addColorStop(1, `rgba(${tint},0.85)`);
    ctx.fillStyle = gradient;
    ctx.beginPath();
    const twist = t * 1.4 + phase * 0.12;
    const ribbon = (inset: number, reverse: boolean) => {
      for (let step = 0; step <= 120; step++) {
        const angle = (reverse ? 120 - step : step) / 120 * Math.PI * 2;
        const r = (radius - inset) * contour(angle, t * 2.4);
        const x = cx + Math.cos(angle + twist) * r * 1.08 + Math.sin(angle * 2 + phase) * size * t * 0.06;
        const y = cy + Math.sin(angle + twist) * r * (0.88 + Math.sin(angle + phase) * 0.09);
        if (step === 0) ctx.moveTo(x, y);
        else ctx.lineTo(x, y);
      }
      ctx.closePath();
    };
    ribbon(0, false);
    ribbon(size * (0.028 + 0.008 * Math.sin(t * 7 + phase)), true);
    ctx.fill("evenodd");
    ctx.strokeStyle = `rgba(${other},0.35)`;
    ctx.lineWidth = Math.max(0.6, width / 1400);
    ctx.stroke();
  }
  if ((!reduced && props.playing) || settling || bass > 0.005 || intensity > 0.005 || pulses.length) frame = requestAnimationFrame(render);
}
function wake() { if (!frame && canvas.value) frame = requestAnimationFrame(render); }
watch(() => props.playing, wake);
function visibility() { wake(); }
onMounted(() => {
  motion = matchMedia("(prefers-reduced-motion: reduce)");
  motion.addEventListener("change", wake);
  observer = new ResizeObserver(entries => {
    const box = entries[0]?.contentRect;
    if (!box || !canvas.value) return;
    // Crisp foreground canvas, with a bounded backing resolution on high-DPI screens.
    width = Math.min(1600, Math.round(box.width * Math.min(devicePixelRatio || 1, 2)));
    height = Math.max(1, Math.round(box.height * width / Math.max(1, box.width)));
    canvas.value.width = width; canvas.value.height = height;
    visible = box.width > 0 && box.height > 0;
    wake();
  });
  observer.observe(canvas.value!);
  intersection = new IntersectionObserver(entries => {
    visible = Boolean(entries[0]?.isIntersecting);
    if (!visible) { cancelAnimationFrame(frame); frame = 0; }
    else { previous = 0; wake(); }
  });
  intersection.observe(canvas.value!);
  motionObserver = new MutationObserver(wake);
  motionObserver.observe(document.documentElement, { attributes: true, attributeFilter: ["class"] });
  document.addEventListener("visibilitychange", visibility);
  wake();
});
onBeforeUnmount(() => {
  request++;
  cancelAnimationFrame(frame);
  observer?.disconnect();
  intersection?.disconnect();
  motionObserver?.disconnect();
  motion?.removeEventListener("change", wake);
  document.removeEventListener("visibilitychange", visibility);
});
</script>

<style scoped>
.music-atmosphere { position: absolute; inset: 0; width: 100%; height: 100%; pointer-events: none; }
</style>
