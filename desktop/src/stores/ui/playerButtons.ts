export type PlayerButtonId =
  | "edit"
  | "shuffle"
  | "prev"
  | "play"
  | "next"
  | "repeat"
  | "like"
  | "dislike"
  | "sleep"
  | "mini"
  | "queue"
  | "lyrics"
  | "speed"
  | "quality"
  | "volume";

export type PlayerZone = "left" | "center" | "right" | "off";

export type PlayerButtonSlots = Record<PlayerButtonId, PlayerZone>;

export type MiniButtonId =
  | "shuffle"
  | "prev"
  | "play"
  | "next"
  | "repeat"
  | "like"
  | "dislike"
  | "lyrics"
  | "volume";

export type MiniButtonSlots = Record<MiniButtonId, boolean>;

export interface PlayerButtonMeta {
  id: PlayerButtonId;
  label: string;
  icon: string;
  hint: string;
  locked?: boolean;
}

export const playerButtonCatalog: PlayerButtonMeta[] = [
  {
    id: "play",
    label: "Старт / пауза",
    icon: "ph:play-fill",
    hint: "Всегда в центре",
    locked: true,
  },
  { id: "prev", label: "Предыдущий", icon: "ph:skip-back-fill", hint: "Трек назад" },
  { id: "next", label: "Следующий", icon: "ph:skip-forward-fill", hint: "Трек вперёд" },
  {
    id: "shuffle",
    label: "Перемешать",
    icon: "ph:shuffle",
    hint: "Случайный порядок",
  },
  {
    id: "repeat",
    label: "Повтор",
    icon: "ph:repeat",
    hint: "Повтор трека или списка",
  },
  {
    id: "like",
    label: "Нравится",
    icon: "ph:heart",
    hint: "Добавить в «Мне нравится»",
  },
  {
    id: "dislike",
    label: "Не нравится",
    icon: "ph:heart-break",
    hint: "Больше не рекомендовать",
  },
  {
    id: "lyrics",
    label: "Текст песни",
    icon: "ph:closed-captioning",
    hint: "Панель с текстом",
  },
  {
    id: "queue",
    label: "Очередь",
    icon: "ph:playlist",
    hint: "Список воспроизведения",
  },
  {
    id: "mini",
    label: "Мини-плеер",
    icon: "ph:picture-in-picture",
    hint: "Компактное окно поверх",
  },
  {
    id: "sleep",
    label: "Таймер сна",
    icon: "ph:clock",
    hint: "Остановить через N минут",
  },
  {
    id: "speed",
    label: "Скорость",
    icon: "ph:gauge",
    hint: "Темп воспроизведения",
  },
  { id: "edit", label: "Настроить плеер", icon: "ph:note-pencil", hint: "Изменить вид и кнопки плеера" },
  { id: "quality", label: "Качество", icon: "ph:barcode", hint: "Битрейт потока" },
  {
    id: "volume",
    label: "Громкость",
    icon: "ph:speaker-high",
    hint: "Кнопка и ползунок",
  },
];

export const miniButtonCatalog: Array<{
  id: MiniButtonId;
  label: string;
  icon: string;
  locked?: boolean;
}> = [
  { id: "play", label: "Старт / пауза", icon: "ph:play-fill", locked: true },
  { id: "prev", label: "Предыдущий", icon: "ph:skip-back-fill", locked: true },
  { id: "next", label: "Следующий", icon: "ph:skip-forward-fill", locked: true },
  { id: "shuffle", label: "Перемешать", icon: "ph:shuffle" },
  { id: "repeat", label: "Повтор", icon: "ph:repeat" },
  { id: "like", label: "Нравится", icon: "ph:heart" },
  { id: "dislike", label: "Не нравится", icon: "ph:heart-break" },
  { id: "lyrics", label: "Текст песни", icon: "ph:closed-captioning" },
  { id: "volume", label: "Громкость", icon: "ph:speaker-high" },
];

export const playerButtonOrder: PlayerButtonId[] = [
  "like",
  "dislike",
  "shuffle",
  "prev",
  "play",
  "next",
  "repeat",
  "lyrics",
  "queue",
  "mini",
  "sleep",
  "speed",
  "edit",
  "quality",
  "volume",
];

export const miniButtonOrder: MiniButtonId[] = [
  "like",
  "shuffle",
  "prev",
  "play",
  "next",
  "repeat",
  "dislike",
  "lyrics",
  "volume",
];

export const defaultPlayerButtonSlots: PlayerButtonSlots = {
  like: "left",
  dislike: "left",
  shuffle: "center",
  prev: "center",
  play: "center",
  next: "center",
  repeat: "center",
  lyrics: "right",
  queue: "right",
  mini: "right",
  sleep: "off",
  speed: "off",
  edit: "off",
  quality: "right",
  volume: "right",
};

export const defaultMiniButtons: MiniButtonSlots = {
  shuffle: false,
  prev: true,
  play: true,
  next: true,
  repeat: false,
  like: true,
  dislike: false,
  lyrics: false,
  volume: false,
};

export const playerZoneLabels: Array<{ value: PlayerZone; label: string }> = [
  { value: "left", label: "Слева" },
  { value: "center", label: "Центр" },
  { value: "right", label: "Справа" },
  { value: "off", label: "Скрыть" },
];
