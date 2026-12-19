import { defineStore } from "pinia";
import { applyEqualizer } from "@/lib/audio";
import { EQ_BANDS, normalizeBands, type Band } from "@/lib/eqBands";

const STORAGE_KEY = "mashiro.equalizer";

export interface EqualizerPreset {
  id: string;
  label: string;
  gains: number[];
  preamp?: number;
  bands?: Band[];
}

export const eqPresets: EqualizerPreset[] = [
  { id: "flat", label: "Ровно", gains: [0, 0, 0, 0, 0, 0, 0, 0, 0, 0] },
  {
    id: "bass",
    label: "Басы",
    gains: [6, 5, 4, 2, 0, 0, 0, 0, 0, 0],
  },
  {
    id: "vocal",
    label: "Голос",
    gains: [-2, -1, 0, 2, 4, 4, 3, 1, 0, -1],
  },
  {
    id: "pop",
    label: "Поп",
    gains: [-1, 1, 3, 4, 3, 1, 0, -1, -1, -2],
  },
  {
    id: "rock",
    label: "Рок",
    gains: [5, 3, 1, -1, -1, 1, 3, 4, 4, 3],
  },
  {
    id: "electronic",
    label: "Электроника",
    gains: [5, 4, 2, 0, -1, 1, 2, 3, 4, 4],
  },
  {
    id: "night",
    label: "Ночь",
    gains: [-3, -2, -1, 0, 1, 2, 1, 0, -1, -2],
  },
  {
    id: "deep",
    label: "Глубокий бас",
    gains: [7, 5, 2, 0, -1, -1, 0, 1, 1, 0],
  },
  {
    id: "soft",
    label: "Мягкий звук",
    gains: [1, 2, 2, 1, 0, 0, -1, -2, -3, -4],
  },
  {
    id: "bright",
    label: "Чёткие высокие",
    gains: [-2, -1, 0, 0, 0, 1, 2, 3, 4, 5],
  },
  {
    id: "speech",
    label: "Подкасты",
    gains: [-6, -4, -2, 0, 2, 3, 4, 2, 0, -2],
  },
  { id: "acoustic", label: "Акустика", gains: [1, 2, 1, 0, 1, 2, 3, 2, 2, 1] },
  { id: "jazz", label: "Джаз", gains: [3, 2, 1, 0, -1, 0, 1, 2, 3, 3] },
  {
    id: "classical",
    label: "Классика",
    gains: [2, 2, 1, 0, -1, -1, 0, 1, 2, 2],
  },
  { id: "hiphop", label: "Хип-хоп", gains: [5, 5, 3, 1, -1, 1, 2, 1, 2, 1] },
  { id: "metal", label: "Метал", gains: [4, 3, 2, -1, -3, 0, 3, 4, 3, 2] },
  { id: "lofi", label: "Лоу-фай", gains: [2, 3, 3, 2, 1, 0, -1, -3, -5, -7] },
  {
    id: "small",
    label: "Динамики ноутбука",
    gains: [-5, -2, 3, 3, 1, 0, 1, 2, 1, 0],
  },
];

function clamp(n: number) {
  return Number.isFinite(n) ? Math.max(-12, Math.min(12, n)) : 0;
}

interface EqualizerState {
  bands: Band[];
  enabled: boolean;
  preamp: number;
  gains: number[];
  preset: string;
  unsupported: boolean;
  savedPresets: EqualizerPreset[];
}

function load(): EqualizerState {
  const base: EqualizerState = {
    enabled: false,
    bands: normalizeBands(),
    preamp: 0,
    gains: EQ_BANDS.map(() => 0),
    preset: "flat",
    unsupported: false,
    savedPresets: [],
  };
  try {
    const saved = JSON.parse(
      localStorage.getItem(STORAGE_KEY) || "{}",
    ) as Partial<EqualizerState>;
    const gains = Array.isArray(saved.gains)
      ? EQ_BANDS.map((_, i) => clamp(Number(saved.gains?.[i] ?? 0)))
      : base.gains;
    const savedPresets = Array.isArray(saved.savedPresets)
      ? saved.savedPresets.filter(
          (p) =>
            typeof p?.id === "string" &&
            p.id.startsWith("user-") &&
            typeof p.label === "string" &&
            Array.isArray(p.gains) &&
            p.gains.length === EQ_BANDS.length &&
            p.gains.every(Number.isFinite),
        )
      : [];
    return {
      ...base,
      bands: normalizeBands(saved.bands),
      enabled: saved.enabled === true,
      preset: saved.preset ?? "flat",
      gains,
      preamp: clamp(saved.preamp ?? 0),
      savedPresets,
    };
  } catch {
    return base;
  }
}

export const useEqualizerStore = defineStore("equalizer", {
  state: (): EqualizerState => load(),

  getters: {
    presets: (s) => [...s.savedPresets, ...eqPresets],
    activePreset(s): string {
      const config = JSON.stringify(s.bands);
      const match = (p: EqualizerPreset) =>
        p.gains.every((v, i) => v === s.gains[i]) &&
        JSON.stringify(p.bands ?? normalizeBands()) === config &&
        (p.preamp === undefined || p.preamp === s.preamp);
      return (
        this.presets.find((p) => p.id === s.preset && match(p))?.id ??
        eqPresets.find(match)?.id ??
        "custom"
      );
    },
  },

  actions: {
    apply() {
      const ok = applyEqualizer(
        this.enabled,
        this.gains,
        this.preamp,
        this.bands,
      );
      this.unsupported = !ok;
      try {
        localStorage.setItem(
          STORAGE_KEY,
          JSON.stringify({
            enabled: this.enabled,
            preamp: this.preamp,
            gains: this.gains,
            bands: this.bands,
            preset: this.preset,
            savedPresets: this.savedPresets,
          }),
        );
      } catch {}
    },

    toggle(value?: boolean) {
      this.enabled = value ?? !this.enabled;
      this.apply();
    },

    editBand(index: number, patch: Partial<Band>, gain?: number) {
      const band = this.bands[index];
      if (!band) return;
      this.bands[index] = normalizeBands(
        this.bands.map((b, i) => (i === index ? { ...band, ...patch } : b)),
      )[index]!;
      if (gain !== undefined) this.gains[index] = clamp(gain);
      this.preset = "custom";
      this.apply();
    },
    resetBand(index: number) {
      this.editBand(index, normalizeBands()[index]!, 0);
    },
    setPreamp(value: number) {
      this.preamp = clamp(value);
      this.apply();
    },

    usePreset(id: string) {
      const preset = this.presets.find((item) => item.id === id);
      if (!preset) return;
      this.gains = preset.gains.map(clamp);
      this.bands = normalizeBands(preset.bands);
      if (preset.preamp !== undefined) this.preamp = clamp(preset.preamp);
      this.preset = preset.id;
      if (!this.enabled) this.enabled = true;
      this.apply();
    },

    savePreset(name: string) {
      const label = name.trim().slice(0, 40);
      if (
        !label ||
        this.presets.some((p) => p.label.toLowerCase() === label.toLowerCase())
      )
        return false;
      const id = "user-" + crypto.randomUUID();
      this.savedPresets.unshift({
        id,
        label,
        gains: [...this.gains],
        bands: normalizeBands(this.bands),
        preamp: this.preamp,
      });
      this.preset = id;
      this.apply();
      return true;
    },
    removePreset(id: string) {
      this.savedPresets = this.savedPresets.filter((p) => p.id !== id);
      if (this.preset === id) this.preset = "custom";
      this.apply();
    },
    reset() {
      this.bands = normalizeBands();
      this.gains = EQ_BANDS.map(() => 0);
      this.preamp = 0;
      this.preset = "flat";
      this.apply();
    },
  },
});
