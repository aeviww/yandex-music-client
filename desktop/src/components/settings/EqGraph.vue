<template>
  <div
    class="scope"
    :class="{ off: !eq.enabled }"
  >
    <div class="plane" ref="plane">
      <canvas ref="canvas" aria-hidden="true" />
      <div
        v-for="hz in ticks"
        :key="hz"
        class="vertical"
        :style="{ left: position(hz) + '%' }"
      >
        <span>{{ hz >= 1000 ? hz / 1000 + "k" : hz }}</span>
      </div>
      <div
        v-for="db in [12, 6, 0, -6, -12]"
        :key="db"
        class="horizontal"
        :class="{ zero: db === 0 }"
        :style="{ top: level(db) + '%' }"
      >
        <span>{{ db > 0 ? "+" : "" }}{{ db }}</span>
      </div>
      <svg viewBox="0 0 600 300" preserveAspectRatio="none" aria-hidden="true">
        <path
          :d="paths.single + ' L600 150 H0 Z'"
          fill="var(--accent)"
          opacity=".15"
        />
        <path
          :d="paths.single"
          stroke="var(--accent)"
          stroke-width="1.3"
          fill="none"
          stroke-dasharray="4 3"
          vector-effect="non-scaling-stroke"
        />
        <path
          :d="paths.total"
          stroke="var(--fg)"
          stroke-width="2"
          fill="none"
          vector-effect="non-scaling-stroke"
        />
      </svg>
      <button
        v-for="(b, i) in eq.bands"
        :key="i"
        class="node"
        :class="{ selected: i === selected, muted: !b.enabled }"
        :style="{
          left: position(b.hz) + '%',
          top: level(hasGain(b.type) ? (eq.gains[i] ?? 0) : 0) + '%',
        }"
        :aria-label="'Полоса ' + (i + 1) + ', ' + b.hz + ' Гц'"
        :aria-pressed="selected === i"
        @focus="selected = i"
        @pointerdown="start($event, i)"
        @pointermove="move($event, i)"
        @lostpointercapture="drag = null"
        @keydown="arrow($event, i)"
        @wheel.prevent="wheel($event, i)"
        @dblclick="eq.resetBand(i)"
      >
        {{ i + 1 }}
      </button>
    </div>
  </div>
</template>
<script setup lang="ts">
import { computed, ref, onMounted, onUnmounted } from "vue";
import { useEqualizerStore } from "@/stores/equalizer";
import { audio, audioRate, frequencyData } from "@/lib/audio";
import { parameters, hasGain } from "@/lib/eqBands";
const selected = defineModel<number>({ required: true });
const eq = useEqualizerStore();
const plane = ref<HTMLElement>(),
  canvas = ref<HTMLCanvasElement>();
const ticks = [20, 50, 100, 200, 500, 1000, 2000, 5000, 10000, 20000];
const position = (hz: number) => (100 * Math.log10(hz / 20)) / 3;
const frequency = (x: number) => 20 * 1000 ** x;
const level = (db: number) => 50 - (db * 100) / 30;
const clamp = (v: number) => Math.max(0, Math.min(1, v));
let drag: { x: number; y: number; hz: number; db: number } | null = null;
function start(e: PointerEvent, i: number) {
  if (e.button !== 0) return;
  selected.value = i;
  const el = e.currentTarget as HTMLElement;
  el.focus({ preventScroll: true });
  el.setPointerCapture(e.pointerId);
  drag = {
    x: e.clientX,
    y: e.clientY,
    hz: eq.bands[i]!.hz,
    db: eq.gains[i] ?? 0,
  };
}
function move(e: PointerEvent, i: number) {
  if (
    !drag ||
    !plane.value ||
    !(e.currentTarget as HTMLElement).hasPointerCapture(e.pointerId)
  )
    return;
  const { width, height } = plane.value.getBoundingClientRect();
  const hz = frequency(
    clamp(position(drag.hz) / 100 + (e.clientX - drag.x) / width),
  );
  const db = drag.db - ((e.clientY - drag.y) * 30) / height;
  eq.editBand(
    i,
    { hz },
    hasGain(eq.bands[i]!.type) ? Math.round(db * 10) / 10 : undefined,
  );
}
function wheel(e: WheelEvent, i: number) {
  selected.value = i;
  const b = eq.bands[i]!;
  if (!b.type.endsWith("shelf"))
    eq.editBand(i, {
      q: Math.round(b.q * 1.12 ** -Math.sign(e.deltaY) * 100) / 100,
    });
}
function arrow(e: KeyboardEvent, i: number) {
  if (!["ArrowUp", "ArrowDown", "ArrowLeft", "ArrowRight"].includes(e.key))
    return;
  e.preventDefault();
  e.stopPropagation();
  const b = eq.bands[i]!;
  if (e.key === "ArrowLeft" || e.key === "ArrowRight")
    eq.editBand(i, {
      hz:
        b.hz +
        (e.key === "ArrowRight" ? 1 : -1) *
          Math.max(1, Math.round(b.hz * 0.02)),
    });
  else if (hasGain(b.type))
    eq.editBand(i, {}, (eq.gains[i] ?? 0) + (e.key === "ArrowUp" ? 0.5 : -0.5));
}
// Measure the target response with the same Web Audio biquads, even in bypass.
const rate = ref(audioRate());
let probe: BiquadFilterNode | undefined;
const paths = computed(() => {
  const frequencies = Float32Array.from({ length: 601 }, (_, i) =>
    Math.min(rate.value * 0.4999, frequency(i / 600)),
  );
  const magnitudes = new Float32Array(601),
    phases = new Float32Array(601),
    total = new Float32Array(601),
    single = new Float32Array(601);
  if (!probe || probe.context.sampleRate !== rate.value)
    probe = new OfflineAudioContext(1, 1, rate.value).createBiquadFilter();
  eq.bands.forEach((b, i) => {
    const t = parameters(b, eq.gains[i] ?? 0, rate.value);
    probe!.type = t.type;
    probe!.frequency.value = t.frequency;
    probe!.gain.value = t.gain;
    probe!.Q.value = t.q;
    probe!.getFrequencyResponse(frequencies, magnitudes, phases);
    magnitudes.forEach((v, j) => {
      const db = 20 * Math.log10(Math.max(1e-8, v));
      total[j] = (total[j] ?? 0) + db;
      if (i === selected.value) single[j] = db;
    });
  });
  const path = (data: Float32Array) =>
    Array.from(
      data,
      (db, i) => (i ? "L" : "M") + i + " " + (150 - 10 * db).toFixed(2),
    ).join("");
  return { total: path(total), single: path(single) };
});
let frame = 0,
  last = 0;
function draw(now: number) {
  if (audio.paused || !canvas.value) return;
  frame = requestAnimationFrame(draw);
  if (now - last < 33) return;
  last = now;
  const bins = frequencyData(),
    c = canvas.value,
    ctx = c.getContext("2d");
  if (!bins || !ctx) return;
  rate.value = audioRate();
  const w = Math.round(c.clientWidth * devicePixelRatio),
    h = Math.round(c.clientHeight * devicePixelRatio);
  if (c.width !== w || c.height !== h) {
    c.width = w;
    c.height = h;
  }
  ctx.clearRect(0, 0, w, h);
  const step = Math.max(2, Math.round(3 * devicePixelRatio));
  ctx.fillStyle = getComputedStyle(c).color;
  for (let x = 0; x < w; x += step) {
    const k = (frequency(x / w) * 2 * bins.length) / rate.value;
    const end = Math.min(
      bins.length,
      Math.ceil((frequency((x + step) / w) * 2 * bins.length) / rate.value),
    );
    let peak = 0;
    for (let j = Math.floor(k); j < end; j++)
      peak = Math.max(peak, bins[j] ?? 0);
    ctx.fillRect(x, h, step - 1, (-h * peak) / 255);
  }
}
function stop() {
  cancelAnimationFrame(frame);
  const c = canvas.value;
  c?.getContext("2d")?.clearRect(0, 0, c.width, c.height);
}
function play() {
  stop();
  frame = requestAnimationFrame(draw);
}
onMounted(() => {
  audio.addEventListener("playing", play);
  audio.addEventListener("pause", stop);
  if (!audio.paused) play();
});
onUnmounted(() => {
  stop();
  audio.removeEventListener("playing", play);
  audio.removeEventListener("pause", stop);
});
</script>
<style scoped>
.scope {
  padding: 16px 22px 34px 40px;
  background: var(--surface);
  color: var(--fg);
  border-radius: 12px;
  border: 1px solid var(--line);
  font: 11px/1.1 var(--app-font);
  font-variant-numeric: tabular-nums;
}
.plane {
  position: relative;
  height: clamp(124px, 70vh - 295px, 332px);
  isolation: isolate;
}
.plane > svg,
.plane canvas {
  position: absolute;
  inset: 0;
  width: 100%;
  height: 100%;
  pointer-events: none;
}
.plane canvas {
  color: var(--accent);
  opacity: 0.45;
  mask-image: linear-gradient(transparent, black 80%);
}
.vertical,
.horizontal {
  position: absolute;
  background: var(--line);
  pointer-events: none;
  color: var(--fg-dim);
}
.vertical {
  height: 100%;
  width: 1px;
}
.horizontal {
  width: 100%;
  height: 1px;
}
.zero {
  background: color-mix(in srgb, var(--fg) 22%, transparent);
}
.vertical span,
.horizontal span {
  position: absolute;
}
.vertical span {
  top: calc(100% + 10px);
  transform: translateX(-50%);
}
.horizontal span {
  right: calc(100% + 12px);
  transform: translateY(-50%);
}
.node {
  position: absolute;
  transform: translate(-50%, -50%);
  background: var(--surface-2);
  color: var(--fg);
  font: 700 12px/1 var(--app-font);
  padding: 0;
  width: 23px;
  height: 23px;
  border: 1px solid color-mix(in srgb, var(--fg) 35%, transparent);

  border-radius: 50%;
  touch-action: none;
  cursor: grab;
  user-select: none;
  transition: background 0.15s, color 0.15s;
}
.node.selected,
.node:focus-visible,
.node:hover {
  background: var(--accent);
  color: var(--on-accent);
  border-color: transparent;
  outline: 2px solid color-mix(in srgb, var(--accent) 45%, transparent);
  outline-offset: 3px;
  z-index: 2;
}
.node:active {
  cursor: grabbing;
}
.node.muted {
  background: var(--surface);
  color: var(--fg-dim);
  border-color: currentColor;
}
.off .plane > svg {
  opacity: 0.55;
}
@container (max-width:480px) {
  .node {
    width: 19px;
    height: 19px;
  }
  .vertical:nth-of-type(even) span {
    display: none;
  }
  .scope {
    padding-inline: 29px 14px;
  }
}
</style>
