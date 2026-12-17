import { expect, test } from "bun:test";
import { applyAppearance, snapshot } from "../src/stores/ui/appearance";
import { defaultInterfaceSettings } from "../src/stores/ui/defaults";

test("appearance presets survive serialization without changing playback or account preferences", () => {
  const source = structuredClone(defaultInterfaceSettings);
  source.theme = "custom";
  source.secondaryBackground = "#112233";
  source.separator = "#224466";
  source.artworkRight = true;
  source.playerHeight = 104;
  source.playerButtons.lyrics = "off";
  source.spacing = 26;
  const saved = JSON.stringify(snapshot(source));
  const target = structuredClone(defaultInterfaceSettings);
  target.crossfadeSeconds = 12;
  target.downloadDir = "Music";
  applyAppearance(target, JSON.parse(saved));
  expect(snapshot(target)).toEqual(snapshot(source));
  expect(target.crossfadeSeconds).toBe(12);
  expect(target.downloadDir).toBe("Music");
  expect(JSON.parse(saved)).not.toHaveProperty("downloadDir");
});

test("applying and resetting layouts does not share button maps with the stored preset", () => {
  const target = structuredClone(defaultInterfaceSettings);
  const preset = snapshot(target);
  preset.playerButtons.queue = "off";
  applyAppearance(target, preset);
  target.playerButtons.queue = "left";
  expect(preset.playerButtons.queue).toBe("off");
  applyAppearance(target, snapshot(defaultInterfaceSettings));
  expect(target).toEqual(defaultInterfaceSettings);
  expect(target.playerButtons).not.toBe(defaultInterfaceSettings.playerButtons);
});
