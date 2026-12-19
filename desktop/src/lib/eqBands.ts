export const EQ_BANDS = [32, 64, 125, 250, 500, 1000, 2000, 4000, 8000, 16000];
export const types = [
  { value: "peaking", label: "Колокол" },
  { value: "lowshelf", label: "Низкая полка" },
  { value: "highshelf", label: "Высокая полка" },
  { value: "highpass", label: "Срез низких" },
  { value: "lowpass", label: "Срез высоких" },
  { value: "notch", label: "Режекторный" },
] as const;
export type Shape = (typeof types)[number]["value"];
export interface Band {
  hz: number;
  q: number;
  type: Shape;
  enabled: boolean;
}
export function normalizeBands(saved?: Partial<Band>[]): Band[] {
  return EQ_BANDS.map((hz, i) => {
    const raw = saved?.[i];
    return {
      hz: Math.round(
        Math.max(20, Math.min(20000, Number.isFinite(raw?.hz) ? raw!.hz! : hz)),
      ),
      q: Math.max(0.1, Math.min(18, Number.isFinite(raw?.q) ? raw!.q! : 1.1)),
      type:
        types.find((t) => t.value === raw?.type)?.value ??
        (i === 0
          ? "lowshelf"
          : i === EQ_BANDS.length - 1
            ? "highshelf"
            : "peaking"),
      enabled: raw?.enabled !== false,
    };
  });
}
export const hasGain = (type: Shape) =>
  type === "peaking" || type.endsWith("shelf");
export function parameters(band: Band, gain: number, rate: number) {
  // Web Audio uses decibels for the Q of lowpass and highpass filters.
  const q =
    band.type === "lowpass" || band.type === "highpass"
      ? 20 * Math.log10(band.q)
      : band.q;
  return {
    type: band.enabled ? band.type : ("peaking" as Shape),
    frequency: Math.min(band.hz, rate * 0.4999),
    q,
    gain: band.enabled && hasGain(band.type) ? gain : 0,
  };
}
