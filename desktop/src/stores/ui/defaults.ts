import type {
  MiniButtonId,
  MiniButtonSlots,
  PlayerButtonId,
  PlayerButtonSlots,
} from "./playerButtons";
import {
  defaultMiniButtons,
  defaultPlayerButtonSlots,
  miniButtonOrder,
  playerButtonOrder,
} from "./playerButtons";
import type { ThemeName } from "./themes";

export type Density = "compact" | "comfortable" | "spacious";
export const trackHeights: Record<Density, number> = {
  compact: 42,
  comfortable: 48,
  spacious: 56,
};
export type CoverStyle = "square" | "soft" | "rounded";
export type AutoWaveSource = "playlist" | "personal";

export type LyricsSource = "auto" | "lrclib" | "genius" | "yandex" | "netease" | "ovh";

export type LyricsFont = "sans" | "serif" | "mono" | "custom";
export type AppFont =
  | "onest"
  | "golos"
  | "manrope"
  | "system"
  | "serif"
  | "mono"
  | "minecraft"
  | "jetbrains"
  | "custom";
export type LyricsAlign = "left" | "center" | "right";
export type LyricsBackdrop = "cover" | "gradient" | "solid";
export type LyricsHighlight = "white" | "accent" | "karaoke";
export type LyricsAnnotationMark = "off" | "underline" | "dot" | "tint";
export type LyricsTranslateMode = "under" | "replace";
export type AiTrackAction = "none" | "skip" | "dislike";

export type TopbarLinkId = "liked" | "playlists" | "stats"
  | "settings" | "wave" | "library" | "search" | "concerts";

export type NavItemId = "home" | "search" | "wave"
  | "liked" | "playlists" | "library" | "stats" | "concerts";

export type HomeSectionId = | "playlists" | "waves" | "picks"
  | "releases" | "neuro" | "recent" | "concerts";

export interface NavItemConfig {
  id: NavItemId;
  label?: string;
  icon?: string;
}

export const defaultTopbarLinks: TopbarLinkId[] = [
  "liked",
  "playlists",
  "concerts",
  "stats",
  "settings",
];

export const defaultSidebarItems: NavItemId[] = [
  "home",
  "search",
  "wave",
  "liked",
  "playlists",
  "library",
  "stats",
];

export const defaultHomeSections: HomeSectionId[] = [
  "playlists",
  "picks",
  "releases",
  "waves",
  "neuro",
  "recent",
];

export const ALL_NAV_ITEM_IDS: readonly NavItemId[] = [
  "home", "search", "wave", "liked", "playlists", "concerts", "library", "stats",
] as const;

export const ALL_TOPBAR_LINK_IDS: readonly TopbarLinkId[] = [
  "liked", "playlists", "concerts", "stats", "settings", "wave", "library", "search",
] as const;

export const ALL_HOME_SECTION_IDS: readonly HomeSectionId[] = [
  "playlists", "waves", "picks", "releases", "concerts", "neuro", "recent",
] as const;

export const DEFAULT_DISCORD_CLIENT_ID = "1532382113821753354";

export interface InterfaceSettings {
  theme: ThemeName;
  accent: string;
  customBackground: string;
  customSurface: string;
  customSurface2: string;
  customText: string;
  secondaryBackground: string;
  separator: string;
  contrast: number;
  panelOpacity: number;
  spacing: number;
  artworkRight: boolean;
  showTrackInfo: boolean;
  showStreamQuality: boolean;
  radius: number;
  density: Density;
  sidebarWidth: number;
  searchWidth: number;
  pagePadding: number;
  cardSize: number;
  textScale: number;
  topbarVisible: boolean;
  topbarHeight: number;
  topbarShowLogo: boolean;
  topbarLogoText: boolean;
  topbarLogoSize: number;
  topbarShowSearch: boolean;
  topbarShowAccount: boolean;
  topbarAccountName: boolean;
  topbarAccountAvatarSize: number;
  topbarShowWindowControls: boolean;
  windowShowMinimize: boolean;
  windowShowMaximize: boolean;
  windowShowClose: boolean;
  windowButtonWidth: number;
  appFont: AppFont;
  appFontCustom: string;
  coverStyle: CoverStyle;
  glass: boolean;
  glassBlur: number;
  animations: boolean;
  thinScrollbar: boolean;
  showPlaylistCovers: boolean;
  showPlayerArtwork: boolean;
  playerButtons: PlayerButtonSlots;
  miniButtons: MiniButtonSlots;
  playerOrder: PlayerButtonId[];
  miniOrder: MiniButtonId[];
  playerHeight: number;
  playerCoverSize: number;
  playerIconSize: number;
  playerGap: number;
  playerSidePadding: number;
  playerProgressWidth: number;
  playerProgressThickness: number;
  playerShowTimes: boolean;
  playerEditMode: boolean;
  sidebarEditMode: boolean;
  topbarEditMode: boolean;
  homeEditMode: boolean;
  playerMetaWidth: number;
  miniShowTime: boolean;
  miniVisualizer: boolean;
  miniOpacity: number;
  miniCoverSize: number;
  miniIconSize: number;
  miniGap: number;
  miniPadding: number;
  miniVolumeSlider: boolean;
  miniVolumeHeight: number;
  miniWidth: number;
  miniHeight: number;
  playerVisualizer: boolean;
  spectrumStyle: "bars" | "mirror" | "dots";
  spectrumAccent: boolean;
  spectrumOpacity: number;
  lyricsFontSize: number;
  lyricsLineHeight: number;
  lyricsWeight: number;
  lyricsFont: LyricsFont;
  lyricsFontCustom: string;
  lyricsBackgroundBlur: number;
  lyricsBackgroundOpacity: number;
  lyricsLineBlur: number;
  lyricsInactive: number;
  lyricsAlign: LyricsAlign;
  lyricsBackdrop: LyricsBackdrop;
  lyricsHighlight: LyricsHighlight;
  lyricsKaraokeWord: boolean;
  lyricsLineEffect: "spring" | "slide" | "fade";
  lyricsWordEffect: "fill" | "drop" | "wave";
  lyricsGlow: boolean;
  lyricsShowArtwork: boolean;
  lyricsMotion: boolean;
  lyricsVisualizer: boolean;
  lyricsShowCredits: boolean;
  lyricsShowOrigin: boolean;
  lyricsAnnotations: boolean;
  lyricsAnnotationMark: LyricsAnnotationMark;
  lyricsProviders: Exclude<LyricsSource,"auto">[];
  lyricsSource: LyricsSource;
  lyricsTranslate: boolean;
  lyricsTranslateTarget: string;
  lyricsTranslateMode: LyricsTranslateMode;
  togetherShowDock: boolean;
  discordEnabled: boolean;
  discordClientId: string;
  discordDetails: string;
  discordState: string;
  discordButtonLabel: string;
  discordShowArtwork: boolean;
  discordShowTime: boolean;
  cacheEnabled: boolean;
  downloadDir: string;
  autoSkipDisliked: boolean;
  preferLocalFiles: boolean;
  crossfadeEnabled: boolean;
  crossfadeSeconds: number;
  gaplessEnabled: boolean;
  normalizeVolume: boolean;
  trimSilence: boolean;
  autoWaveOnQueueEnd: boolean;
  autoWaveSource: AutoWaveSource;
  repeatPlaylistAlways: boolean;
  censorBypass: boolean;
  censorBadge: boolean;
  minimizeToTray: boolean;
  aiTrackAction: AiTrackAction;
  resumeLastSession: boolean;
  resumeAutoplay: boolean;
  topbarLinks: TopbarLinkId[];
  sidebarItems: NavItemId[];
  showSidebarEditButton: boolean;
  showHomeEditButton: boolean;
  homeWave: boolean;
  homeResume: boolean;
  homeSections: HomeSectionId[];
  sidebarLabels: Partial<Record<NavItemId, string>>;
  sidebarIcons: Partial<Record<NavItemId, string>>;
  topbarLabels: Partial<Record<TopbarLinkId, string>>;
  topbarIcons: Partial<Record<TopbarLinkId, string>>;
  homeLabels: Partial<Record<HomeSectionId, string>>;
}

export const defaultInterfaceSettings: InterfaceSettings = {
  theme: "oled",
  accent: "#ffb59e",
  customBackground: "#09090b",
  customSurface: "#151518",
  customSurface2: "#1c1c20",
  customText: "#f5f5f7",
  secondaryBackground: "",
  separator: "",
  contrast: 64,
  panelOpacity: 100,
  spacing: 16,
  artworkRight: false,
  showTrackInfo: true,
  showStreamQuality: false,
  radius: 9,
  density: "comfortable",
  sidebarWidth: 230,
  searchWidth: 480,
  pagePadding: 32,
  cardSize: 142,
  textScale: 100,
  topbarVisible: true,
  topbarHeight: 48,
  topbarShowLogo: false,
  topbarLogoText: true,
  topbarLogoSize: 24,
  topbarShowSearch: true,
  topbarShowAccount: true,
  topbarAccountName: true,
  topbarAccountAvatarSize: 28,
  topbarShowWindowControls: true,
  windowShowMinimize: true,
  windowShowMaximize: true,
  windowShowClose: true,
  windowButtonWidth: 44,
  appFont: "onest",
  appFontCustom: "",
  coverStyle: "soft",
  glass: false,
  glassBlur: 24,
  animations: true,
  thinScrollbar: false,
  showPlaylistCovers: true,
  showPlayerArtwork: true,
  playerButtons: { ...defaultPlayerButtonSlots },
  miniButtons: { ...defaultMiniButtons },
  playerOrder: [...playerButtonOrder],
  miniOrder: [...miniButtonOrder],
  playerHeight: 78,
  playerCoverSize: 48,
  playerIconSize: 18,
  playerGap: 6,
  playerSidePadding: 16,
  playerProgressWidth: 100,
  playerProgressThickness: 4,
  playerShowTimes: true,
  playerEditMode: false,
  sidebarEditMode: false,
  topbarEditMode: false,
  homeEditMode: false,
  playerMetaWidth: 260,
  miniShowTime: true,
  miniVisualizer: true,
  miniOpacity: 100,
  miniCoverSize: 38,
  miniIconSize: 15,
  miniGap: 6,
  miniPadding: 10,
  miniVolumeSlider: true,
  miniVolumeHeight: 40,
  miniWidth: 396,
  miniHeight: 152,
  playerVisualizer: true,
  spectrumStyle: "bars",
  spectrumAccent: false,
  spectrumOpacity: 50,
  lyricsFontSize: 36,
  lyricsLineHeight: 1.18,
  lyricsWeight: 700,
  lyricsFont: "sans",
  lyricsFontCustom: "",
  lyricsBackgroundBlur: 38,
  lyricsBackgroundOpacity: 20,
  lyricsLineBlur: 0,
  lyricsInactive: 32,
  lyricsAlign: "left",
  lyricsBackdrop: "cover",
  lyricsHighlight: "white",
  lyricsKaraokeWord: true,
  lyricsLineEffect: "spring",
  lyricsWordEffect: "drop",
  lyricsGlow: false,
  lyricsShowArtwork: true,
  lyricsMotion: true,
  lyricsVisualizer: true,
  lyricsShowCredits: true,
  lyricsShowOrigin: true,
  lyricsAnnotations: true,
  lyricsAnnotationMark: "underline",
  lyricsProviders: ["lrclib","yandex","netease","genius","ovh"],
  lyricsSource: "auto",
  lyricsTranslate: false,
  lyricsTranslateTarget: "ru",
  lyricsTranslateMode: "under",
  togetherShowDock: true,
  discordEnabled: true,
  discordClientId: DEFAULT_DISCORD_CLIENT_ID,
  discordDetails: "{title}",
  discordState: "{artist}",
  discordButtonLabel: "Слушать в Яндекс Музыке",
  discordShowArtwork: true,
  discordShowTime: true,
  cacheEnabled: true,
  downloadDir: "",
  autoSkipDisliked: true,
  preferLocalFiles: true,
  crossfadeEnabled: true,
  crossfadeSeconds: 4,
  gaplessEnabled: false,
  normalizeVolume: false,
  trimSilence: false,
  autoWaveOnQueueEnd: true,
  autoWaveSource: "playlist",
  repeatPlaylistAlways: false,
  censorBypass: true,
  censorBadge: true,
  minimizeToTray: true,
  aiTrackAction: "none",
  resumeLastSession: true,
  resumeAutoplay: true,
  topbarLinks: [...defaultTopbarLinks],
  sidebarItems: [...defaultSidebarItems],
  showSidebarEditButton: true,
  showHomeEditButton: true,
  homeWave: true,
  homeResume: true,
  homeSections: [...defaultHomeSections],
  sidebarLabels: {},
  sidebarIcons: {},
  topbarLabels: {},
  topbarIcons: {},
  homeLabels: {},
};
