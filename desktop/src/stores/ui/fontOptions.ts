import type { AppFont } from "./defaults";

export const fonts: Array<{ value: AppFont; label: string; title: string }> = [
  {
    value: "onest",
    label: "Onest",
    title: "Onest - геометрический гротеск, близкий к шрифту Spotify",
  },
  {
    value: "golos",
    label: "Golos Text",
    title: "Golos Text - нейтральный шрифт с отличной кириллицей",
  },
  {
    value: "manrope",
    label: "Manrope",
    title: "Manrope - современный геометрический гротеск",
  },
  {
    value: "minecraft",
    label: "Minecraft",
    title: "Pixelify Sans - пиксельный шрифт в духе Minecraft",
  },
  {
    value: "jetbrains",
    label: "JetBrains Mono",
    title: "JetBrains Mono - моноширинный шрифт с поддержкой кириллицы",
  },
  {
    value: "system",
    label: "Системный",
    title: "Системный шрифт Windows",
  },
  {
    value: "serif",
    label: "Антиква",
    title: "Классическая антиква",
  },
  {
    value: "mono",
    label: "Моно",
    title: "Системный моноширинный шрифт",
  },
  {
    value: "custom",
    label: "Свой шрифт",
    title: "Указать имя любого установленного шрифта",
  },
];
