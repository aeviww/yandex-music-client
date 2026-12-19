import type { HomeSectionId, NavItemId, TopbarLinkId } from "@/stores/ui/defaults";

export interface NavItemMeta {
  id: NavItemId;
  to: string;
  label: string;
  icon: string;
  description: string;
  locked?: boolean;
}

export interface TopbarLinkMeta {
  id: TopbarLinkId;
  to: string;
  label: string;
  icon: string;
  description: string;
  locked?: boolean;
}

export interface HomeSectionMeta {
  id: HomeSectionId;
  label: string;
  editorLabel: string;
  icon: string;
  description: string;
}

export const ALL_NAV_ITEMS: Record<NavItemId, NavItemMeta> = {
  home: {
    id: "home",
    to: "/",
    label: "Главное",
    icon: "ph:house",
    description: "Главная страница с персональными рекомендациями",
    locked: true,
  },
  search: {
    id: "search",
    to: "/search",
    label: "Поиск",
    icon: "ph:magnifying-glass",
    description: "Поиск по каталогу",
  },
  wave: {
    id: "wave",
    to: "/wave",
    label: "Моя волна",
    icon: "ph:waves",
    description: "Персональная радиостанция",
  },
  liked: {
    id: "liked",
    to: "/liked",
    label: "Мне нравится",
    icon: "ph:heart",
    description: "Треки с лайками",
  },
  playlists: {
    id: "playlists",
    to: "/playlists",
    label: "Коллекция",
    icon: "ph:book-open",
    description: "Плейлисты из Яндекс Музыки",
  },
  library: {
    id: "library",
    to: "/library",
    label: "Поиск в библиотеке",
    icon: "ph:funnel-simple",
    description: "Поиск и фильтры по локальной фонотеке",
  },
  concerts: {
    id: "concerts",
    to: "/concerts",
    label: "Концерты",
    icon: "ph:calendar",
    description: "Афиша предстоящих концертов",
  },
  stats: {
    id: "stats",
    to: "/stats",
    label: "Статистика",
    icon: "ph:chart-bar",
    description: "Статистика прослушиваний",
  },
};

export const navItemCatalog: NavItemMeta[] = Object.values(ALL_NAV_ITEMS);

export const ALL_PROFILE_LINKS: Record<TopbarLinkId, TopbarLinkMeta> = {
  liked: {
    id: "liked",
    to: "/liked",
    label: "Любимое",
    icon: "ph:heart",
    description: "Треки с лайками",
  },
  playlists: {
    id: "playlists",
    to: "/playlists",
    label: "Коллекция",
    icon: "ph:book-open",
    description: "Плейлисты из Яндекс Музыки",
  },
  stats: {
    id: "stats",
    to: "/stats",
    label: "Статистика",
    icon: "ph:chart-bar",
    description: "Статистика прослушиваний",
  },
  concerts: {
    id: "concerts",
    to: "/concerts",
    label: "Концерты",
    icon: "ph:calendar",
    description: "Афиша предстоящих концертов",
  },
  settings: {
    id: "settings",
    to: "/settings",
    label: "Настройки",
    icon: "ph:gear",
    description: "Параметры приложения (обязательный пункт)",
    locked: true,
  },
  wave: {
    id: "wave",
    to: "/wave",
    label: "Моя волна",
    icon: "ph:waves",
    description: "Персональная радиостанция",
  },
  library: {
    id: "library",
    to: "/library",
    label: "Поиск в библиотеке",
    icon: "ph:funnel-simple",
    description: "Поиск и фильтры по фонотеке",
  },
  search: {
    id: "search",
    to: "/search",
    label: "Поиск",
    icon: "ph:magnifying-glass",
    description: "Поиск по каталогу",
  },
};

export const topbarLinkCatalog: TopbarLinkMeta[] = Object.values(ALL_PROFILE_LINKS);

export const ALL_HOME_SECTIONS: Record<HomeSectionId, HomeSectionMeta> = {
  playlists: {
    id: "playlists",
    label: "Плейлисты",
    editorLabel: "Плейлисты",
    icon: "ph:playlist",
    description: "Ваши плейлисты из Яндекс Музыки",
  },
  waves: {
    id: "waves",
    label: "Миксы",
    editorLabel: "Миксы",
    icon: "ph:waves",
    description: "Радиостанции по жанрам и настроению",
  },
  picks: {
    id: "picks",
    label: "Рекомендации",
    editorLabel: "Рекомендации",
    icon: "ph:sparkle",
    description: "Персональные рекомендации исполнителей и альбомов",
  },
  releases: {
    id: "releases",
    label: "Новые релизы",
    editorLabel: "Новые релизы",
    icon: "ph:images",
    description: "Новые альбомы и синглы",
  },
  concerts: {
    id: "concerts",
    label: "концерты для вас",
    editorLabel: "Концерты для вас",
    icon: "ph:calendar",
    description: "Концерты артистов из вашей библиотеки",
  },
  neuro: {
    id: "neuro",
    label: "Нейромузыка",
    editorLabel: "Нейромузыка",
    icon: "ph:headphones",
    description: "Звуки для работы и отдыха",
  },
  recent: {
    id: "recent",
    label: "Недавно слушали",
    editorLabel: "Недавно прослушанные",
    icon: "ph:clock-counter-clockwise",
    description: "Недавно прослушанные альбомы и треки",
  },
};

export const homeSectionCatalogList: HomeSectionMeta[] = Object.values(ALL_HOME_SECTIONS);
