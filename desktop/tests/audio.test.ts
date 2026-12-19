import { expect, test } from "bun:test";

test("closing a trailer releases pending fades and allows the next load", async () => {
  const original = { Audio: globalThis.Audio, window: globalThis.window };
  Object.assign(globalThis, {
    Audio: class { paused = false; volume = 1; },
    window: { setInterval },
  });
  const timeout = Bun.sleep(1000).then(() => "fade did not settle");
  try {
    const { audio, fadeOut, fadeIn, cancelFade } = await import("../src/lib/audio");
    for (let i = 0; i < 20; i++) {
      const pending = fadeOut(500);
      cancelFade(0.7);
      expect(await Promise.race([pending, timeout])).toBe(false);
      expect(audio.volume).toBe(0.7);
    }
    const replaced = fadeOut(500);
    await fadeIn(0.8, 25);
    expect(await Promise.race([replaced, timeout])).toBe(false);
    expect(audio.volume).toBe(0.8);
    expect(await fadeOut(25)).toBe(true);
    expect(audio.volume).toBe(0);
  } finally {
    Object.assign(globalThis, original);
  }
}, 1500);

test("manual volume and mute take precedence during fades", async () => {
  const original = { Audio: globalThis.Audio, window: globalThis.window };
  Object.assign(globalThis, {
    Audio: class { paused = false; volume = 1; },
    window: { setInterval },
  });
  try {
    const { audio, fadeOut, fadeIn, setPlaybackVolume } = await import("../src/lib/audio");
    const rising = fadeIn(1, 100);
    setPlaybackVolume(0.35);
    await rising;
    expect(audio.volume).toBe(0.35);
    const falling = fadeOut(100);
    setPlaybackVolume(0);
    await Bun.sleep(45);
    expect(audio.volume).toBe(0);
    await falling;
    expect(audio.volume).toBe(0);
  } finally {
    Object.assign(globalThis, original);
  }
});
