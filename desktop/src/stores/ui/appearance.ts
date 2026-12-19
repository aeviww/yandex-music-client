import type { InterfaceSettings } from "./defaults";

export const colors = [
  ["customBackground","Фон"], ["secondaryBackground","Боковая панель"],
  ["customSurface","Поверхность"], ["customSurface2","Меню"],
  ["customText","Текст"], ["accent","Акцент"], ["separator","Разделители"],
] as const;
export const ranges = [
  ["contrast","Контраст текста",48,94], ["panelOpacity","Непрозрачность плеера",40,100],
  ["sidebarWidth","Боковая панель",184,320], ["spacing","Интервалы",10,32],
  ["pagePadding","Поля",16,64], ["cardSize","Обложки",112,224],
  ["radius","Скругление",0,26], ["playerHeight","Высота плеера",64,128],
  ["playerCoverSize","Обложка плеера",32,104], ["playerGap","Интервал кнопок",2,12],
] as const;
export const densities = [["compact","Плотно"],["comfortable","Обычно"],["spacious","Свободно"]] as const;
export const toggles = [
  ["showPlayerArtwork","Обложка в плеере"], ["artworkRight","Обложка справа"],
  ["showTrackInfo","Название и исполнитель"],
  ["playerShowTimes","Время трека"], ["playerVisualizer","Визуализатор"],
  ["showPlaylistCovers","Обложки плейлистов"], ["topbarShowSearch","Строка поиска"],
  ["topbarShowAccount","Профиль"], ["lyricsShowArtwork","Обложка в тексте песни"],
  ["animations","Анимации"],
] as const;
const keys = [...colors.map(c => c[0]), ...ranges.map(r => r[0]), ...toggles.map(t => t[0]),
  "topbarHeight", "topbarShowLogo", "topbarLogoSize", "topbarLogoText", "searchWidth",
  "lyricsFont", "lyricsFontSize", "lyricsWeight", "lyricsFontCustom", "lyricsLineHeight",
  "lyricsBackgroundBlur", "lyricsBackgroundOpacity", "lyricsLineBlur", "lyricsGlow",
  "lyricsInactive", "lyricsBackdrop", "lyricsHighlight", "lyricsLineEffect", "lyricsWordEffect", "lyricsKaraokeWord", "lyricsAlign", "lyricsMotion",
  "spectrumAccent", "spectrumStyle", "spectrumOpacity", "theme","density","playerButtons","playerOrder","playerIconSize","playerProgressWidth","playerProgressThickness","playerMetaWidth","playerSidePadding","coverStyle","glass","glassBlur","appFont","appFontCustom","textScale","thinScrollbar"] as const;
export type Appearance = Pick<InterfaceSettings, typeof keys[number]>;
export type Preset = { name: string; values: Appearance };

export function snapshot(source: InterfaceSettings): Appearance {
  return JSON.parse(JSON.stringify(Object.fromEntries(keys.map(key => [key, source[key]]))));
}

export function applyAppearance(target: InterfaceSettings, values: Partial<Appearance>) {
  const entries = keys.filter(key => values[key] !== undefined).map(key => [key, values[key]]);
  Object.assign(target, JSON.parse(JSON.stringify(Object.fromEntries(entries))));
}
