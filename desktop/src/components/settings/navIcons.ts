export interface NavIconItem {
  id: string;
  name: string;
  category: string;
  tags: string[];
}

export const NAV_ICONS: NavIconItem[] = [
  { id: "ph:house", name: "Дом", category: "Навигация", tags: ["главное", "дом", "старт", "home"] },
  { id: "ph:house-line", name: "Дом с сердцем", category: "Навигация", tags: ["главное", "дом", "home"] },
  { id: "ph:house-simple", name: "Умный дом", category: "Навигация", tags: ["главное", "дом", "home"] },
  { id: "ph:buildings", name: "Дом с Wi-Fi", category: "Навигация", tags: ["главное", "дом", "home"] },
  { id: "ph:compass", name: "Компас", category: "Навигация", tags: ["навигация", "обзор", "исследовать", "compass"] },
  { id: "ph:planet", name: "Планета", category: "Навигация", tags: ["мир", "космос", "планета", "planet"] },
  { id: "ph:globe", name: "Земля", category: "Навигация", tags: ["мир", "земля", "earth", "глобус"] },
  { id: "ph:navigation-arrow", name: "Стрелка навигации", category: "Навигация", tags: ["навигация", "направление"] },
  { id: "ph:rocket", name: "Ракета", category: "Навигация", tags: ["ракета", "быстро", "rocket"] },

  { id: "ph:magnifying-glass", name: "Поиск", category: "Поиск", tags: ["поиск", "найти", "search"] },
  { id: "ph:magnifying-glass-plus", name: "Поиск кода", category: "Поиск", tags: ["поиск", "найти", "search"] },
  { id: "ph:funnel-simple", name: "Фильтр 1", category: "Поиск", tags: ["фильтр", "библиотека", "filter"] },
  { id: "ph:funnel", name: "Фильтр 2", category: "Поиск", tags: ["фильтр", "воронка", "filter"] },
  { id: "ph:funnel-simple-bold", name: "Фильтр 3", category: "Поиск", tags: ["фильтр", "filter"] },
  { id: "ph:scan", name: "Скан", category: "Поиск", tags: ["сканирование", "скан", "scan"] },
  { id: "ph:target", name: "Радар", category: "Поиск", tags: ["радар", "поиск", "радио"] },
  { id: "ph:sparkle", name: "Искры", category: "Поиск", tags: ["новое", "рекомендации", "магия", "sparkles"] },
  { id: "ph:flame", name: "Огонь", category: "Поиск", tags: ["хиты", "популярное", "огонь", "fire", "тренд"] },

  { id: "ph:waves", name: "Волна", category: "Музыка", tags: ["волна", "радио", "поток", "wave"] },
  { id: "ph:music-note", name: "Нота", category: "Музыка", tags: ["музыка", "нота", "песня", "music"] },
  { id: "ph:music-notes", name: "Ноты 2", category: "Музыка", tags: ["музыка", "ноты", "music"] },
  { id: "ph:playlist", name: "Плейлист нот", category: "Музыка", tags: ["музыка", "треки", "music"] },
  { id: "ph:headphones", name: "Наушники 1", category: "Музыка", tags: ["наушники", "звук", "headphones"] },
  { id: "ph:headset", name: "Наушники 2", category: "Музыка", tags: ["наушники", "headphone"] },
  { id: "ph:disc", name: "Диск", category: "Музыка", tags: ["диск", "винил", "альбом", "disc"] },
  { id: "ph:images", name: "Альбом 1", category: "Музыка", tags: ["альбом", "обложка", "винил", "album"] },
  { id: "ph:vinyl-record", name: "Альбом 2", category: "Музыка", tags: ["альбом", "пластинка", "album"] },
  { id: "ph:microphone-stage", name: "Микрофон 1", category: "Музыка", tags: ["микрофон", "текст", "артист", "вокал", "mic"] },
  { id: "ph:microphone", name: "Микрофон 2", category: "Музыка", tags: ["микрофон", "подкаст", "mic"] },
  { id: "ph:radio", name: "Радио", category: "Музыка", tags: ["радио", "волна", "станция", "radio"] },
  { id: "ph:broadcast", name: "Антенна", category: "Музыка", tags: ["радио", "приемник", "антенна", "сигнал", "radio", "antenna"] },
  { id: "ph:cell-signal-full", name: "Радиосигнал", category: "Музыка", tags: ["радио", "приемник", "сигнал", "волны", "radio", "signal"] },
  { id: "ph:equalizer", name: "Эквалайзер", category: "Музыка", tags: ["звук", "модуль", "частоты", "эквалайзер", "спектр", "equalizer"] },
  { id: "ph:waveform", name: "Аудиоволна", category: "Музыка", tags: ["звук", "волна", "аудио", "трек", "waveform"] },
  { id: "ph:speaker-hifi", name: "Колонка", category: "Музыка", tags: ["колонка", "динамик", "speaker"] },
  { id: "ph:speaker-high", name: "Громкость", category: "Музыка", tags: ["громкость", "звук", "volume"] },

  { id: "ph:book-open", name: "Книга 2", category: "Коллекции", tags: ["коллекция", "книга", "библиотека", "book"] },
  { id: "ph:books", name: "Книга 5", category: "Коллекции", tags: ["коллекция", "книги"] },
  { id: "ph:book-bookmark", name: "Книга 6", category: "Коллекции", tags: ["коллекция", "книги"] },
  { id: "ph:folder", name: "Папка", category: "Коллекции", tags: ["папка", "каталог", "folder"] },
  { id: "ph:folder-open", name: "Открытая папка", category: "Коллекции", tags: ["папка", "библиотека", "folder"] },
  { id: "ph:archive", name: "Архив", category: "Коллекции", tags: ["архив", "хранилище", "archive"] },
  { id: "ph:cube", name: "Коробка", category: "Коллекции", tags: ["коробка", "бокс", "хранилище"] },
  { id: "ph:stack", name: "Слои", category: "Коллекции", tags: ["слои", "стек", "подборки", "layers"] },
  { id: "ph:squares-four", name: "Сетка", category: "Коллекции", tags: ["сетка", "каталог", "плитка", "grid"] },
  { id: "ph:list-checks", name: "Чеклист", category: "Коллекции", tags: ["список", "очередь", "треки"] },

  { id: "ph:heart", name: "Сердце (контур)", category: "Избранное", tags: ["мне нравится", "любимое", "лайк", "сердце", "heart", "like"] },
  { id: "ph:heart-fill", name: "Сердце (заливка)", category: "Избранное", tags: ["мне нравится", "сердце", "лайк", "heart"] },
  { id: "ph:star", name: "Звезда (контур)", category: "Избранное", tags: ["звезда", "топ", "избранное", "star"] },
  { id: "ph:star-fill", name: "Звезда (заливка)", category: "Избранное", tags: ["звезда", "star"] },
  { id: "ph:thumbs-up", name: "Палец вверх", category: "Избранное", tags: ["лайк", "класс", "нравится", "thumb"] },
  { id: "ph:medal", name: "Награда", category: "Избранное", tags: ["награда", "медаль", "топ", "award"] },
  { id: "ph:trophy", name: "Кубок", category: "Избранное", tags: ["кубок", "лидер", "победа", "trophy"] },
  { id: "ph:bookmark", name: "Закладка", category: "Избранное", tags: ["закладка", "сохранить", "bookmark"] },

  { id: "ph:chart-bar", name: "Гистограмма", category: "Статистика", tags: ["статистика", "график", "диаграмма", "stats", "chart"] },
  { id: "ph:chart-pie", name: "Круговая диаграмма", category: "Статистика", tags: ["статистика", "доли", "pie"] },
  { id: "ph:chart-line", name: "График тренда", category: "Статистика", tags: ["статистика", "рост", "динамика", "график", "тренд", "chart"] },
  { id: "ph:clock", name: "Часы", category: "Статистика", tags: ["время", "часы", "таймер", "time"] },
  { id: "ph:clock-counter-clockwise", name: "История", category: "Статистика", tags: ["история", "недавнее", "повтор", "history"] },
  { id: "ph:calendar", name: "Календарь", category: "Статистика", tags: ["календарь", "дата", "день", "calendar"] },
  { id: "ph:gauge", name: "Дашборд", category: "Статистика", tags: ["дашборд", "панель", "сводка"] },

  { id: "ph:users-three", name: "Пользователь 2", category: "Профиль", tags: ["профиль", "аккаунт", "пользователь", "user"] },
  { id: "ph:user", name: "Пользователь 1", category: "Профиль", tags: ["профиль", "user"] },
  { id: "ph:user-circle", name: "Пользователь 3", category: "Профиль", tags: ["профиль", "user"] },
  { id: "ph:identification-card", name: "Пользователь 4", category: "Профиль", tags: ["профиль", "user"] },
  { id: "ph:users", name: "Группа", category: "Профиль", tags: ["группа", "сообщество", "вместе", "together"] },

  { id: "ph:gear", name: "Шестерёнка", category: "Настройки", tags: ["настройки", "параметры", "опции", "settings"] },
  { id: "ph:gear-six", name: "Шестеренка 2", category: "Настройки", tags: ["настройки", "settings"] },
  { id: "ph:sliders", name: "Вертикальные ползунки", category: "Настройки", tags: ["настройки", "settings"] },
  { id: "ph:sliders-horizontal", name: "Горизонтальные ползунки", category: "Настройки", tags: ["настройки", "параметры", "ползунки", "settings"] },
  { id: "ph:wrench", name: "Инструменты", category: "Настройки", tags: ["инструменты", "утилиты", "tool"] },
  { id: "ph:hammer", name: "Молоток", category: "Настройки", tags: ["инструменты", "ремонт", "настройка", "ключ", "молоток", "hammer"] },
  { id: "ph:file-text", name: "Ползунки", category: "Настройки", tags: ["ползунки", "параметры", "настройки", "sliders"] },
  { id: "ph:sidebar", name: "Панель слева", category: "Настройки", tags: ["интерфейс", "раскладка", "боковая панель", "layout"] },

  { id: "ph:lightning", name: "Молния", category: "Символы", tags: ["молния", "быстро", "энергия", "lightning"] },
  { id: "ph:sun", name: "Солнце", category: "Символы", tags: ["солнце", "свет", "день", "sun"] },
  { id: "ph:moon", name: "Луна", category: "Символы", tags: ["луна", "ночь", "темнота", "moon"] },
  { id: "ph:bell", name: "Колокольчик", category: "Символы", tags: ["уведомления", "звонок", "колокольчик", "bell", "notification"] },
  { id: "ph:bell-ringing", name: "Звонок", category: "Символы", tags: ["уведомления", "звонок", "колокольчик", "bell"] },
  { id: "ph:gift", name: "Подарок", category: "Символы", tags: ["подарок", "бонус", "gift"] },
  { id: "ph:push-pin", name: "Пин", category: "Символы", tags: ["закрепить", "булавка", "pin"] },
  { id: "ph:share-network", name: "Поделиться", category: "Символы", tags: ["поделиться", "ссылка", "share"] },
];

export function searchNavIcons(query: string): NavIconItem[] {
  const q = query.trim().toLowerCase();
  if (!q) return NAV_ICONS;

  const matches = NAV_ICONS.filter(
    (item) =>
      item.name.toLowerCase().includes(q) ||
      item.id.toLowerCase().includes(q) ||
      item.category.toLowerCase().includes(q) ||
      item.tags.some((t) => t.toLowerCase().includes(q)),
  );

  return matches;
}
