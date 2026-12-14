import { onBeforeUnmount, onMounted, watch, type Ref } from "vue";
import { frequencyData } from "@/lib/audio";
import { usePlayerStore } from "@/stores/player/index";

interface VisualizerOptions {
  bars?: number;
  style?: () => "bars" | "mirror" | "dots";
  accent?: () => boolean;
}

export function useVisualizer(
  canvas: Ref<HTMLCanvasElement | null>,
  enabled: () => boolean,
  options: VisualizerOptions = {},
) {
  const player = usePlayerStore();
  const barCount = options.bars ?? 56;
  const levels = new Array<number>(barCount).fill(0);
  let rafId = 0;

  function frame() {
    const el = canvas.value;
    if (!el) {
      rafId = 0;
      return;
    }
    const ctx = el.getContext("2d");
    if (!ctx) {
      rafId = 0;
      return;
    }

    const dpr = window.devicePixelRatio || 1;
    const w = el.clientWidth;
    const h = el.clientHeight;
    const pw = Math.round(w * dpr);
    const ph = Math.round(h * dpr);
    if (el.width !== pw || el.height !== ph) {
      el.width = pw;
      el.height = ph;
    }
    ctx.setTransform(dpr, 0, 0, dpr, 0, 0);
    ctx.clearRect(0, 0, w, h);

    const playing = player.isPlaying;
    const data = playing ? frequencyData() : null;
    const usable = data ? Math.floor(data.length * 0.66) : 0;
    const step = data ? Math.max(1, Math.floor(usable / barCount)) : 1;

    const style = options.style?.() ?? "bars";
    const color =
      getComputedStyle(document.documentElement)
        .getPropertyValue(options.accent?.() ? "--accent" : "--fg")
        .trim() || "#f5f5f7";
    const gap = 2;
    const bw = Math.max(1, (w - gap * (barCount - 1)) / barCount);
    ctx.fillStyle = color;

    let maxLevel = 0;
    for (let i = 0; i < barCount; i++) {
      let target = 0;
      if (data && data.length) {
        let sum = 0;
        for (let j = 0; j < step; j++) sum += data[i * step + j] ?? 0;
        const raw = sum / step / 255;
        target = raw * raw;
      }
      const cur = levels[i] ?? 0;
      const ease = target > cur ? 0.42 : 0.08;
      const next = cur + (target - cur) * ease;
      levels[i] = next;
      if (next > maxLevel) maxLevel = next;

      if (next <= 0.002) continue;
      const bh = Math.max(2, next * h);
      const x = i * (bw + gap);
      ctx.globalAlpha = 0.08 + next * 0.34;
      if (style === "dots") {
        const radius = Math.max(1, Math.min(4, bw / 2));
        ctx.beginPath();
        ctx.arc(x + bw / 2, h - radius - next * (h - 2 * radius), radius, 0, Math.PI * 2);
        ctx.fill();
      } else {
        ctx.fillRect(x, style === "mirror" ? (h - bh) / 2 : h - bh, bw, bh);
      }
    }
    ctx.globalAlpha = 1;

    if (!playing && maxLevel < 0.004) {
      rafId = 0;
      return;
    }
    rafId = requestAnimationFrame(frame);
  }

  function start() {
    stop();
    if (enabled()) rafId = requestAnimationFrame(frame);
  }

  function stop() {
    if (rafId) cancelAnimationFrame(rafId);
    rafId = 0;
  }

  watch(enabled, start, { flush: "post" });
  watch(
    () => player.isPlaying,
    (playing) => {
      if (playing) start();
    },
  );

  onMounted(start);
  onBeforeUnmount(stop);

  return { start, stop };
}
