import { expect, test } from "bun:test";
import { normalizeClips } from "../src/lib/clipMetadata";

test("artist blocks use id and nested cover video, details use clipId", () => {
  const block = { items: [{ data: { clip: {
    id: 637132, title: "Клип", cover: { videoUrl: "https://strm.yandex.ru/preview.mp4" },
  } } }] };
  const cards = normalizeClips(block);
  expect(cards[0].clipId).toBe(637132);
  expect(cards[0].previewUrl).toBe("https://strm.yandex.ru/preview.mp4");
  const details = { clipId: "637132", playerId: "3206258248167752281" };
  for (const input of [[details, ...cards], [...cards, details]]) {
    const merged = normalizeClips(input);
    expect(merged).toHaveLength(1);
    expect(merged[0].playerId).toBe(details.playerId);
  }
});
