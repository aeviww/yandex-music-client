import { expect, test } from "bun:test";
import { artworkPalette, cachedPalette, fallbackPalette } from "../src/lib/artworkPalette";

test("wave palette survives remounts, shares pending images and follows artwork changes", async () => {
  const originalImage = Object.getOwnPropertyDescriptor(globalThis, "Image");
  const originalDocument = Object.getOwnPropertyDescriptor(globalThis, "document");
  let loads = 0;
  class Cover {
    onload!: () => void;
    onerror!: () => void;
    url = "";
    set src(url: string) {
      this.url = url;
      loads++;
      queueMicrotask(() => url === "broken" ? this.onerror() : this.onload());
    }
  }
  function createElement() {
    let pixel: number[] = [];
    return {
      getContext: () => ({
        drawImage(image: Cover) {
          pixel = image.url === "blue" ? [0, 0, 255, 255] : [255, 0, 0, 255];
        },
        getImageData: () => ({ data: pixel }),
      }),
    };
  }
  try {
    Object.defineProperty(globalThis, "Image", { configurable: true, value: Cover });
    Object.defineProperty(globalThis, "document", { configurable: true, value: { createElement } });
    const [first, second] = await Promise.all([artworkPalette("red"), artworkPalette("red")]);
    expect(first).toBe(second);
    expect(first[0]).toBe("#ff0000");
    expect(cachedPalette("red")).toBe(first);
    expect(await artworkPalette("red")).toBe(first);
    expect(loads).toBe(1);
    expect(cachedPalette("blue")).toBeUndefined();
    expect((await artworkPalette("blue"))[0]).toBe("#0000ff");
    expect(cachedPalette("red")).toBe(first);
    expect(await artworkPalette("broken")).toEqual(fallbackPalette);
    expect(cachedPalette("broken")).toBeUndefined();
    for (let i = 0; i < 80; i++) await artworkPalette(String(i));
    expect(cachedPalette("red")).toBeUndefined();
  } finally {
    for (const [key, descriptor] of [["Image", originalImage], ["document", originalDocument]] as const) {
      if (descriptor) Object.defineProperty(globalThis, key, descriptor);
      else Reflect.deleteProperty(globalThis, key);
    }
  }
});
