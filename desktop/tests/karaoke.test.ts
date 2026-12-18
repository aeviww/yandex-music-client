import { expect, test } from "bun:test";
import { karaokeWindow, wordFrame, wordTimeline } from "../src/lib/karaoke";
import { defaultPlayerButtonSlots, playerButtonOrder } from "../src/stores/ui/playerButtons";

test("player editor starts in the hidden tray", () => {
  expect(defaultPlayerButtonSlots.edit).toBe("off");
  expect(playerButtonOrder.filter(id => id === "edit")).toHaveLength(1);
});

test("karaoke preserves spaces and covers the entire line", () => {
  const text = "Раз,  два три!";
  const words = wordTimeline(text);
  expect(words.map(item => item.word + item.space).join("")).toBe(text);
  expect(words[0]!.start).toBe(0);
  expect(words[0]!.end).toBe(words[1]!.start);
  expect(words[2]!.end).toBe(1);
  expect(wordTimeline("   ")).toEqual([]);
});

test("word frames follow seeks and settle on the baseline", () => {
  expect(wordFrame(0.5, 0.5, 1, "drop").offset).toBeLessThan(0);
  expect(wordFrame(1, 0.5, 1, "drop")).toEqual({ fill: 100, offset: 0 });
  expect(wordFrame(0, 0.5, 1, "drop")).toEqual({ fill: 0, offset: 0 });
  expect(wordFrame(0.75, 0.5, 1, "wave").offset).toBeLessThan(0);
  expect(wordFrame(0.75, 0.5, 1, "fill")).toEqual({ fill: 50, offset: 0 });
});

test("karaoke previews one line, skips blanks and keeps a long break", () => {
  const lines = ["", "Раз", "", "Два", "Три"].map((text, i) => ({ text, time_ms: i * 5000 }));
  const indices = (active: number) => karaokeWindow(lines, active).map(item => item.i);
  expect(indices(-1)).toEqual([1]);
  expect(indices(1)).toEqual([1, 3]);
  expect(indices(2)).toEqual([2, 3]);
  expect(indices(4)).toEqual([4]);
  lines[2]!.time_ms = 14700;
  expect(indices(2)).toEqual([3]);
  expect(wordFrame(0.5, 0, 1, "drop").offset).toBeGreaterThan(0);
});
