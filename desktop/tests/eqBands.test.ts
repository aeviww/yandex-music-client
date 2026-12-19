import { expect, test } from "bun:test";
import { EQ_BANDS, normalizeBands, parameters } from "../src/lib/eqBands";

test("legacy presets retain the fixed frequencies and shelf filters", () => {
  const bands = normalizeBands();
  expect(bands.map((b) => b.hz)).toEqual(EQ_BANDS);
  expect(bands[0]!.type).toBe("lowshelf");
  expect(bands.at(-1)!.type).toBe("highshelf");
  expect(bands.slice(1, -1).every((b) => b.type === "peaking")).toBe(true);
});

test("a bypassed cut is neutral and preserves its original parameters", () => {
  const [cut] = normalizeBands([{ type: "lowpass", q: 0.71, hz: 20000 }]);
  const bypass = parameters({ ...cut!, enabled: false }, 6, 32000);
  expect(bypass.type).toBe("peaking");
  expect(bypass.gain).toBe(0);
  const active = parameters(cut!, 6, 32000);
  expect(active.type).toBe("lowpass");
  expect(active.frequency).toBeLessThan(16000);
  expect(active.q).toBeCloseTo(-2.975);
  expect(active.gain).toBe(0);
});

test("invalid saved controls stay in range", () => {
  const bands = normalizeBands([{ hz: -1, q: Infinity }, { hz: NaN, q: 25 }]);
  expect(bands[0]).toMatchObject({ hz: 20, q: 1.1 });
  expect(bands[1]).toMatchObject({ hz: 64, q: 18 });
});
