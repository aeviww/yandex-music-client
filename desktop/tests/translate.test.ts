import { expect, test } from "bun:test";
import { translateLines } from "../src/lib/translate";

test("keeps repetitions and pauses when a provider joins lines", async () => {
  const lines = ["one", "", "two", "one"];
  const calls: string[] = [];
  const translated = await translateLines("ru", lines, undefined, async (_, text) => {
    calls.push(text);
    return text === "one" ? "один" : text === "two" ? "два" : "один два";
  });
  expect(translated).toEqual(["один", "", "два", "один"]);
  expect(calls).toEqual(["one\ntwo", "one", "two"]);
});

test("splits long songs without losing line order", async () => {
  const lines = Array.from({ length: 140 }, (_, i) => "Длинная строка " + i);
  let count = 0;
  const translated = await translateLines("en", lines, undefined, async (_, text) => {
    count++;
    expect(encodeURIComponent(text).length).toBeLessThan(3401);
    return text.toUpperCase();
  });
  expect(count).toBeGreaterThan(1);
  expect(translated).toEqual(lines.map(line => line.toUpperCase()));
});
