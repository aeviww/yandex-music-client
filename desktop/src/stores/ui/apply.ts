import { Dark } from "quasar";
import { trackHeights, type AppFont, type InterfaceSettings, type LyricsFont } from "./defaults";
import { isLightColor, themePalettes } from "./themes";

const appFonts: Record<Exclude<AppFont, "custom">, string> = {
  onest: '"Onest", "Segoe UI", system-ui, sans-serif',
  golos: '"Golos Text", "Segoe UI", system-ui, sans-serif',
  manrope: '"Manrope", "Segoe UI", system-ui, sans-serif',
  system: '"Segoe UI Variable Text", "Segoe UI", system-ui, sans-serif',
  serif: 'Georgia, "Times New Roman", serif',
  mono: '"Cascadia Code", Consolas, monospace',
  minecraft: '"Pixelify Sans", "Segoe UI", system-ui, sans-serif',
  jetbrains: '"JetBrains Mono", "Cascadia Code", Consolas, monospace',
};

function normalizeFontStack(raw: string): string {
  const value = (raw || "").trim();
  if (!value) return "";
  const stack = value
    .split(",")
    .map((part) => part.trim().replace(/^["']|["']$/g, ""))
    .filter(Boolean)
    .map((part) => (/^[a-zA-Z0-9-]+$/.test(part) ? part : `"${part}"`));
  return stack.join(", ");
}

export function appFontStack(settings: Pick<InterfaceSettings,"appFont"|"appFontCustom">): string {
  if (settings.appFont === "custom") {
    return normalizeFontStack(settings.appFontCustom) || appFonts.onest;
  }
  return appFonts[settings.appFont] ?? appFonts.onest;
}

const lyricsFonts: Record<LyricsFont, string> = {
  sans: "inherit",
  serif:
    '"Iowan Old Style", "Palatino Linotype", Georgia, "Times New Roman", serif',
  mono: 'ui-monospace, "JetBrains Mono", "Cascadia Code", Consolas, monospace',
  custom: "inherit",
};

function lyricsFontStack(settings: InterfaceSettings): string {
  if (settings.lyricsFont !== "custom") {
    return lyricsFonts[settings.lyricsFont] ?? "inherit";
  }
  const raw = (settings.lyricsFontCustom || "").trim();
  if (!raw) return "inherit";
  const stack = raw
    .split(",")
    .map((part) => part.trim().replace(/^["']|["']$/g, ""))
    .filter(Boolean)
    .map((part) => (/^[a-zA-Z0-9-]+$/.test(part) ? part : `"${part}"`));
  return stack.length ? `${stack.join(", ")}, sans-serif` : "inherit";
}

export function applyInterfaceSettings(settings: InterfaceSettings): void {
  const root = document.documentElement;
  const preset =
    settings.theme === "custom" ? null : themePalettes[settings.theme];

  const background = preset?.background ?? settings.customBackground;
  const surface = preset?.surface ?? settings.customSurface;
  const surface2 = preset?.surface2 ?? settings.customSurface2;
  const light = isLightColor(background);
  const hover =
    preset?.hover ??
    (light
      ? `color-mix(in srgb, ${surface2} 88%, black)`
      : `color-mix(in srgb, ${surface2} 76%, white)`);
  const rawText = preset?.text ?? settings.customText;
  const text =
    !preset && rawText.toLowerCase() === background.toLowerCase()
      ? light
        ? "#16161a"
        : "#f5f5f7"
      : rawText;
  const line = settings.separator || (light ? "rgba(0, 0, 0, 0.105)" : "rgba(255, 255, 255, 0.085)");
  const fgDim = `color-mix(in srgb, ${text} ${settings.contrast}%, ${background})`;
  const fgFaint = `color-mix(in srgb, ${text} ${settings.contrast - 14}%, ${background})`;
  const editorBg = light
    ? `color-mix(in srgb, ${surface2} 90%, black)`
    : `color-mix(in srgb, ${surface2} 58%, black)`;
  const trackHeight = trackHeights[settings.density] ?? trackHeights.comfortable;

  const vars: Record<string, string> = {
    "--bg": background,
    "--secondary": settings.secondaryBackground || `color-mix(in srgb, ${background} 60%, ${light ? "white" : "black"})`,
    "--player-bg": `color-mix(in srgb, ${background} ${settings.panelOpacity}%, transparent)`,
    "--topbar-bg": settings.glass ? `color-mix(in srgb, ${background} ${settings.panelOpacity}%, transparent)` : background,
    "--on-accent": isLightColor(settings.accent) ? "#161315" : "#ffffff",
    "--radius-control": "calc(var(--radius) * .67)",
    "--radius-item": "calc(var(--radius) * .83)",
    "--radius-card": "calc(var(--radius) * 1.16)",
    "--radius-panel": "calc(var(--radius) * 1.33)",
    "--art-radius": settings.coverStyle === "square" ? "2px" : settings.coverStyle === "rounded" ? "calc(var(--radius) * 1.5)" : "calc(var(--radius) * .8)",
    "--elev-1": "0 6px 20px -10px var(--shadow-soft)",
    "--elev-2": "0 10px 24px -12px var(--shadow-soft)",
    "--space": `${settings.spacing}px`,
    "--page-top-gap": "calc(var(--space) + 7px)",
    "--header-space": settings.topbarVisible ? "calc(var(--topbar-height) + 5px)" : "0px",
    "--scroll-size": settings.thinScrollbar ? "5px" : "8px",
    "--spectrum-opacity": String(settings.spectrumOpacity / 100),
    "--mini-height": `${settings.miniHeight}px`,
    "--mini-width": `${settings.miniWidth}px`,
    "--q-primary": settings.accent,
    "--q-accent": settings.accent,
    "--q-dark": surface,
    "--q-dark-page": background,
    "--surface": surface,
    "--surface-2": surface2,
    "--hover": hover,
    "--fg": text,
    "--fg-dim": fgDim,
    "--fg-faint": fgFaint,
    "--line": line,
    "--shadow-strong": light ? "rgba(15, 18, 26, 0.22)" : "rgba(0, 0, 0, 0.75)",
    "--shadow-soft": light ? "rgba(15, 18, 26, 0.12)" : "rgba(0, 0, 0, 0.45)",
    "--editor-bg": editorBg,
    "--accent": settings.accent,
    "--radius": `${settings.radius}px`,
    "--track-height": `${trackHeight}px`,
    "--sidebar-width": `${settings.sidebarWidth}px`,
    "--topbar-height": `${settings.topbarHeight}px`,
    "--topbar-logo": `${settings.topbarLogoSize}px`,
    "--topbar-avatar": `${settings.topbarAccountAvatarSize}px`,
    "--window-button-width": `${settings.windowButtonWidth}px`,
    "--search-width": `${settings.searchWidth}px`,
    "--page-padding": `${settings.pagePadding}px`,
    "--card-size": `${settings.cardSize}px`,
    "--text-scale": `${settings.textScale / 100}`,
    "--app-font": appFontStack(settings),
    "--glass-blur": `${settings.glassBlur}px`,
    "--lyrics-size": `${settings.lyricsFontSize}px`,
    "--lyrics-line-height": `${settings.lyricsLineHeight}`,
    "--lyrics-weight": `${settings.lyricsWeight}`,
    "--lyrics-font": lyricsFontStack(settings),
    "--lyrics-inactive": `${settings.lyricsInactive / 100}`,
    "--lyrics-bg-blur": `${settings.lyricsBackgroundBlur}px`,
    "--lyrics-bg-opacity": `${settings.lyricsBackgroundOpacity / 100}`,
    "--lyrics-line-blur": `${settings.lyricsLineBlur}px`,
    "--player-height": `${settings.playerHeight}px`,
    "--player-cover": `${settings.playerCoverSize}px`,
    "--player-icon": `${settings.playerIconSize}px`,
    "--player-gap": `${settings.playerGap}px`,
    "--player-pad": `${settings.playerSidePadding}px`,
    "--player-progress-width": `${settings.playerProgressWidth}%`,
    "--player-meta-width": `${settings.playerMetaWidth}px`,
    "--mini-opacity": `${settings.miniOpacity / 100}`,
    "--mini-cover": `${settings.miniCoverSize}px`,
    "--mini-icon": `${settings.miniIconSize}px`,
    "--mini-gap": `${settings.miniGap}px`,
    "--mini-pad": `${settings.miniPadding}px`,
    "--mini-volume-height": `${settings.miniVolumeHeight}px`,
  };

  for (const [name, value] of Object.entries(vars)) {
    root.style.setProperty(name, value);
  }

  root.dataset.mode = light ? "light" : "dark";
  Dark.set(!light);

  root.dataset.motion = settings.animations ? "on" : "off";
  root.dataset.font = settings.appFont;
}
