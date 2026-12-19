<template>
  <svg
    ref="ribbon"
    class="ribbon"
    aria-hidden="true"
    viewBox="0 0 1440 800"
    preserveAspectRatio="none"
    fill="none"
  >
    <defs>
      <linearGradient id="setup-spectrum">
        <stop stop-color="var(--accent)" />
        <stop offset=".18" stop-color="var(--fg)" />
        <stop offset=".42" stop-color="var(--accent)" stop-opacity=".55" />
        <stop offset=".72" stop-color="var(--accent)" />
        <stop offset=".87" stop-color="var(--fg)" />
        <stop offset="1" stop-color="var(--accent)" />
      </linearGradient>
    </defs>
    <g
      v-for="(paths, index) in layers"
      :key="index"
      stroke="url(#setup-spectrum)"
      :stroke-opacity="index ? 0.26 : 0.72"
    >
      <path v-for="(line, i) in paths" :key="i" :d="line.d" />
    </g>
  </svg>
</template>
<script setup lang="ts">
import { ref, watchEffect } from "vue";
const props = defineProps<{ interactive: boolean }>();
const ribbon = ref<SVGSVGElement>();

// Sample both Bézier segments analytically to avoid synchronous SVG length queries.
function cubic(a: number, b: number, c: number, d: number, t: number) {
  const u = 1 - t;
  return u * u * u * a + 3 * u * u * t * b + 3 * u * t * t * c + t * t * t * d;
}
const layers = [0, 1].map((layer) =>
  Array.from({ length: 58 }, (_, i) => {
    const t = i / 57;
    const [x0, y0, x1, y1, x2, y2, x3, y3, x5, y5, x6, y6] = layer
      ? [
          -80,
          700 - 360 * t,
          200,
          170 + 290 * t,
          230,
          830 - 170 * t,
          680,
          689 + 60 * t,
          1220,
          180 + 590 * t,
          1530,
          500 - 410 * t,
        ]
      : [
          -80,
          250 + 230 * t,
          250,
          280 + 480 * t,
          235,
          850 - 340 * t,
          705,
          710 + 25 * t,
          1170,
          60 + 690 * t,
          1530,
          390 - 270 * t,
        ];
    const d = `M ${x0} ${y0} C ${x1} ${y1} ${x2} ${y2} ${x3} ${y3} S ${x5} ${y5} ${x6} ${y6}`;
    const points = Array.from({ length: 97 }, (_, j) => {
      const u = j / 48;
      return u <= 1
        ? { x: cubic(x0, x1, x2, x3, u), y: cubic(y0, y1, y2, y3, u) }
        : {
            x: cubic(x3, 2 * x3 - x2, x5, x6, u - 1),
            y: cubic(y3, 2 * y3 - y2, y5, y6, u - 1),
          };
    });
    return { d, points };
  }),
);
const round = (n: number) => Math.round(n * 10) / 10;

watchEffect((cleanup) => {
  const svg = ribbon.value;
  if (!svg || !props.interactive) return;
  const reduced = window.matchMedia("(prefers-reduced-motion: reduce)");
  const groups = Array.from(svg.querySelectorAll("g"));
  const curves = groups.map((group, index) =>
    Array.from(group.querySelectorAll("path"), (path, i) => ({
      path,
      ...layers[index][i],
      bent: false,
    })),
  );
  let frame = 0,
    last = 0,
    strength = 0,
    active = false;
  let x = 0,
    y = 0,
    targetX = 0,
    targetY = 0,
    trailX = 0,
    trailY = 0;

  const pulses: { origin: DOMPoint; start: number }[] = [];
  function pulse(event: PointerEvent) {
    if (
      reduced.matches ||
      event.button !== 0 ||
      (event.target instanceof Element && event.target.closest("button"))
    )
      return;
    if (pulses.length === 3) pulses.shift();
    pulses.push({
      origin: new DOMPoint(event.clientX, event.clientY),
      start: performance.now(),
    });
    if (!frame) frame = requestAnimationFrame(draw);
  }
  function restore() {
    pulses.length = 0;
    cancelAnimationFrame(frame);
    frame = last = strength = 0;
    active = false;
    for (const group of curves)
      for (const line of group) line.path.setAttribute("d", line.d);
  }

  function draw(time: number) {
    const dt = last ? Math.min(64, time - last) : 16;
    last = time;
    const follow = 1 - Math.exp(-dt / 65);
    const drag = 1 - Math.exp(-dt / 165);
    x += (targetX - x) * follow;
    y += (targetY - y) * follow;
    trailX += (x - trailX) * drag;
    trailY += (y - trailY) * drag;
    strength += (Number(active) - strength) * (active ? follow : drag);
    while (pulses.length && time - pulses[0].start > 1200) pulses.shift();
    if (!pulses.length && strength < 0.002 && !active) {
      restore();
      return;
    }
    groups
      .map((group) => group.getScreenCTM()?.inverse())
      .forEach((inverse, index) => {
        // Convert through the animated SVG transform so the pull stays under the cursor.

        if (!inverse) return;
        const tip = new DOMPoint(x, y).matrixTransform(inverse);
        const anchor = new DOMPoint(trailX, trailY).matrixTransform(inverse);
        const rings = pulses.map(({ origin, start }) => {
          const age = Math.max(0, time - start) / 1200;
          return {
            center: origin.matrixTransform(inverse),
            distance: age * 1300,
            amplitude: (index ? 29 : 49) * (1 - age) ** 2,
          };
        });
        const radius = 235;
        const pull = strength * (index ? 0.58 : 0.94);
        const offsetX = tip.x - anchor.x,
          offsetY = tip.y - anchor.y;
        const limit = Math.min(
          1,
          110 / Math.max(1, Math.hypot(offsetX, offsetY)),
        );
        for (const line of curves[index]) {
          const near =
            rings.length ||
            line.points.some(
              (p) =>
                Math.abs(p.x - anchor.x) < radius &&
                Math.abs(p.y - anchor.y) < radius,
            );
          if (!near) {
            if (line.bent) line.path.setAttribute("d", line.d);
            line.bent = false;
            continue;
          }
          const first = line.points[0];
          let prevX = first.x,
            prevY = first.y;
          let d = "M" + prevX + " " + prevY + " Q";
          // Each pair of adjacent samples shares a midpoint, so tangents stay continuous.
          for (let i = 1; i < line.points.length; i++) {
            const point = line.points[i];
            const dx = point.x - anchor.x,
              dy = point.y - anchor.y;
            const falloff = Math.max(
              0,
              1 - (dx * dx + dy * dy) / (radius * radius),
            );
            const weight = falloff * falloff * pull;
            let px = point.x + (offsetX * limit - dx) * weight;
            let py = point.y + (offsetY * limit - dy) * weight;
            for (const ring of rings) {
              const rx = point.x - ring.center.x,
                ry = point.y - ring.center.y;
              const distance = Math.sqrt(rx * rx + ry * ry);
              const phase = (distance - ring.distance) / 105;
              if (Math.abs(phase) >= 1) continue;
              const displacement =
                (ring.amplitude *
                  Math.sin(Math.PI * phase) *
                  (1 - phase * phase) ** 2) /
                Math.max(36, distance);
              px += rx * displacement;
              py += ry * displacement;
            }
            d +=
              round(prevX) +
              " " +
              round(prevY) +
              " " +
              round((prevX + px) / 2) +
              " " +
              round((prevY + py) / 2) +
              " ";
            prevX = px;
            prevY = py;
          }
          line.bent = true;
          line.path.setAttribute("d", d + "L" + prevX + " " + prevY);
        }
      });
    if (
      !pulses.length &&
      active &&
      strength > 0.999 &&
      Math.abs(trailX - targetX) + Math.abs(trailY - targetY) < 0.1
    ) {
      frame = 0;
      last = 0;
    } else frame = requestAnimationFrame(draw);
  }

  function move(event: PointerEvent) {
    if (event.pointerType === "touch" || reduced.matches) return;
    targetX = event.clientX;
    targetY = event.clientY;
    active = true;
    if (frame) return;
    if (!strength) {
      x = trailX = targetX;
      y = trailY = targetY;
    }
    frame = requestAnimationFrame(draw);
  }
  const release = () => {
    active = false;
    if (!frame && strength) frame = requestAnimationFrame(draw);
  };
  window.addEventListener("pointerdown", pulse);
  window.addEventListener("pointermove", move);
  document.documentElement.addEventListener("pointerleave", release);
  window.addEventListener("blur", release);
  reduced.addEventListener("change", restore);
  cleanup(() => {
    window.removeEventListener("pointerdown", pulse);
    window.removeEventListener("pointermove", move);
    document.documentElement.removeEventListener("pointerleave", release);
    window.removeEventListener("blur", release);
    reduced.removeEventListener("change", restore);
    restore();
  });
});
</script>
<style scoped>
.ribbon {
  position: absolute;
  inset: 0;
  width: 100%;
  height: 100%;
  pointer-events: none;
  z-index: -1;
  transition:
    transform 0.9s var(--ease),
    opacity 0.65s;
}
.ribbon > g {
  transform-origin: center;
  animation: breathe 11s ease-in-out infinite alternate;
}
.ribbon > g + g {
  animation-direction: alternate-reverse;
  animation-duration: 15s;
}
@keyframes breathe {
  to {
    transform: translateY(4%) scale(1.08, 0.86) rotate(3deg);
  }
}
@media (prefers-reduced-motion: reduce) {
  .ribbon > g {
    animation: none;
  }
  .ribbon {
    transition: none;
  }
}
</style>
