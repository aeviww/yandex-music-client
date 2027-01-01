use super::Shape;
use serde::{Deserialize, Serialize};

macro_rules! options {
 ($name:ident {$($field:ident:$ty:ty=$val:expr),* $(,)?})=>{
 #[derive(Clone,PartialEq,Eq,Deserialize,Serialize)]
 #[serde(default,deny_unknown_fields)]
 pub struct $name {$(pub $field:$ty),*}
 impl Default for $name {fn default()->Self {Self{$($field:$val),*}}}
 };
}
#[derive(Clone, Copy, PartialEq, Eq, Deserialize, Serialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum Effect {
    #[default]
    None,
    Fade,
    Lift,
    Slide,
    Bounce,
    Custom,
}
options!(Motion {
    effect:  Effect = Effect::Lift,
    ms:  u16 = 190,
    distance:  u8 = 4,
    frames:  Vec<[i8;3]> = Vec::new()
});
options!(Panel {
    opacity: u8 = 100,
    blur: u8 = 0,
    inset: u8 = 0,
    radius: u8 = 0,
    font: u8 = 0,
    size: u8 = 13,
    text: Option<[u8;3]> = None
});
options!(Item {
    key: String = String::new(),
    hidden: bool = false,
    label: String = String::new(),
    glyph: String = String::new(),
    font: u8 = 0,
    size: u8 = 0,
    motion: Motion = Motion {
        effect: Effect::None,
        ..Default::default()
    }
});
pub const NAV: &[(&str, &str)] = &[
    ("home", "Главное"),
    ("search", "Поиск"),
    ("wave", "Моя волна"),
    ("liked", "Мне нравится"),
    ("collection", "Коллекция"),
    ("library", "Поиск в библиотеке"),
    ("stats", "Статистика"),
];
pub const ACCOUNT: &[(&str, &str)] = &[("settings", "Настройки"), ("logout", "Выйти")];
pub const BUTTONS: &[(&str, &str)] = &[
    ("cover", "Обложка"),
    ("title", "Название"),
    ("like", "Мне нравится"),
    ("dislike", "Не нравится"),
    ("shuffle", "Перемешать"),
    ("prev", "Предыдущий"),
    ("play", "Воспроизведение"),
    ("next", "Следующий"),
    ("repeat", "Повтор"),
    ("lyrics", "Текст"),
    ("quality", "Качество"),
    ("mini", "Мини-плеер"),
    ("queue", "Очередь"),
    ("mute", "Звук"),
    ("volume", "Громкость"),
];
pub fn items(list: &[(&str, &str)]) -> Vec<Item> {
    list.iter()
        .map(|(key, _)| Item {
            key: key.to_string(),
            ..Default::default()
        })
        .collect()
}
#[derive(Clone, Copy, PartialEq, Eq, Deserialize, Serialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum Mode {
    #[default]
    Full,
    Icons,
    Hover,
}
options!(Sidebar {
    panel: Panel = Panel::default(),
    width: u16 = 0,
    row: u8 = 36,
    icon: u8 = 18,
    radius: u8 = 9,
    mode: Mode = Mode::Full,
    logo: bool = true,
    gear: bool = true,
    logo_size: u8 = 22,
    brand: Item = Item::default(),
    settings: Motion = Motion::default(),
    expand: Motion = Motion{effect:Effect::Slide,..Default::default()},
    collapse: Motion = Motion{effect:Effect::Slide,..Default::default()},
    items: Vec<Item> = items(NAV)
});
options!(Header {
    panel: Panel = Panel::default(),
    color: Option<[u8;3]> = None,
    position: u8 = 0,
    width: u16 = 460,
    height: u8 = 34,
    placeholder: String = "Найти трек, артиста или альбом".into(),
    radius: u8 = 10,
    profile_radius: u8 = 10,
    login: bool = true,
    typing: Motion = Motion::default(),
    open: Motion = Motion::default(),
    close: Motion = Motion::default(),
    back: Motion = Motion::default(),
    profile: Item = Item::default(),
    search: Item = Item::default(),
    items: Vec<Item> = items(ACCOUNT)
});
#[derive(Clone, Copy, PartialEq, Eq, Deserialize, Serialize, Debug)]
#[serde(rename_all = "snake_case")]
pub enum VolumeDisplay {
    Slider,
    Percent,
    Both,
}

options!(Volume {
    display: Option<VolumeDisplay> = None,
    percent: bool = false,
    read_only_percent: bool = false,
    width: u8 = 96,
    shape: Shape = Shape::Line,
    thickness: u8 = 4,
    amplitude: u8 = 5,
    waves: u8 = 3,
    knob_size: u8 = 12,
    round: bool = true,
    progress: Option<[u8;3]> = None,
    rail: Option<[u8;3]> = None
});
#[derive(Clone, Copy, PartialEq, Eq, Deserialize, Serialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum TimelineSpan {
    #[default]
    Full,
    Center,
}

options!(Player {
    height: Option<u8> = None,
    panel: Panel = Panel::default(),
    cover: u8 = 48,
    cover_width: u8 = 48,
    top: bool = false,
    timeline_span: TimelineSpan = TimelineSpan::Full,
    timeline_width: u8 = 100,
    timeline_align: u8 = 50,
    timeline_times: bool = true,
    title_width: u8 = 98,
    control_gap: u8 = 6,
    timeline: Motion = Motion{effect:Effect::None,..Default::default()},
    track: Motion = Motion::default(),
    like: Motion = Motion{effect:Effect::Bounce,..Default::default()},
    dislike: Motion = Motion::default(),
    volume: Volume = Volume::default(),
    items: Vec<Item> = items(BUTTONS)
});
options!(LayoutSpec {
    sidebar: Sidebar = Sidebar::default(),
    header: Header = Header::default(),
    player: Player = Player::default()
});

impl LayoutSpec {
    pub fn valid(&self) -> bool {
        let s = &self.sidebar;
        let h = &self.header;
        let p = &self.player;
        let v = &p.volume;
        let valid_list = |list: &[Item], allowed: &[(&str, &str)], menu: bool| {
            list.len() <= allowed.len() + if menu { NAV.len() } else { 0 }
                && list.iter().enumerate().all(|(i, a)| {
                    let has = |opts: &[(&str, &str)]| opts.iter().any(|(k, _)| *k == a.key);
                    (has(allowed) || menu && has(NAV)) && !list[..i].iter().any(|x| x.key == a.key)
                })
        };
        valid_list(&s.items, NAV, false)
            && valid_list(&h.items, ACCOUNT, true)
            && valid_list(&p.items, BUTTONS, false)
            && [&s.panel, &h.panel, &p.panel].iter().all(|a| {
                a.opacity <= 100
                    && a.inset <= 20
                    && a.radius <= 48
                    && a.blur <= 40
                    && a.font <= 9
                    && (10..=24).contains(&a.size)
            })
            && s.items
                .iter()
                .chain(&h.items)
                .chain(&p.items)
                .chain([&s.brand, &h.profile, &h.search])
                .all(|a| {
                    a.label.chars().count() <= 64
                        && a.glyph.chars().count() <= 4
                        && a.font <= 9
                        && (a.size == 0 || (10..=24).contains(&a.size))
                        && a.motion.valid()
                })
            && [
                &s.expand,
                &s.collapse,
                &s.settings,
                &h.typing,
                &h.open,
                &h.close,
                &h.back,
                &p.timeline,
                &p.track,
                &p.like,
                &p.dislike,
            ]
            .iter()
            .all(|a| a.valid())
            && (s.width == 0 || (170..=380).contains(&s.width))
            && (30..=64).contains(&s.row)
            && (12..=28).contains(&s.icon)
            && (16..=44).contains(&s.logo_size)
            && s.radius <= 32
            && h.radius <= 32
            && h.profile_radius <= 32
            && h.position <= 100
            && (120..=900).contains(&h.width)
            && (28..=60).contains(&h.height)
            && h.placeholder.chars().count() <= 96
            && p.height.is_none_or(|h| (60..=140).contains(&h))
            && (28..=88).contains(&p.cover)
            && (28..=128).contains(&p.cover_width)
            && (20..=100).contains(&p.timeline_width)
            && p.timeline_align <= 100
            && (80..=220).contains(&p.title_width)
            && (2..=12).contains(&p.control_gap)
            && (48..=200).contains(&v.width)
            && (1..=8).contains(&v.thickness)
            && v.amplitude <= 7
            && (1..=12).contains(&v.waves)
            && v.knob_size <= 24
    }
}
impl Motion {
    fn valid(&self) -> bool {
        self.ms <= 1200
            && self.distance <= 16
            && self.frames.len() <= 12
            && self.frames.iter().all(|[x, y, a]| {
                (-24..=24).contains(x) && (-24..=24).contains(y) && (0..=100).contains(a)
            })
    }
}

impl Player {
    // Limit artwork only for rendering. Increasing the height restores the chosen dimensions.
    pub fn fitted(&self) -> Self {
        let mut player = self.clone();
        if let Some(height) = self.height {
            let limit = height.saturating_sub(24).max(28);
            if player.cover > limit {
                player.cover_width = (u16::from(player.cover_width) * u16::from(limit)
                    / u16::from(player.cover)) as u8;
                player.cover = limit;
            }
        }
        player
    }

    pub fn strip_height(&self, row: f32, legacy: f32) -> f32 {
        let inner = match self.height {
            Some(h) => f32::from(h).max(row + 24.),
            None => legacy.max(row + 36.),
        };
        inner + 2. * f32::from(self.panel.inset)
    }

    pub fn play_size(&self) -> f32 {
        if self.height.is_some_and(|h| h <= 68) { 30. } else { 38. }
    }
}

impl Volume {
    pub fn mode(&self) -> VolumeDisplay {
        self.display.unwrap_or(if self.percent {
            VolumeDisplay::Percent
        } else {
            VolumeDisplay::Slider
        })
    }
    pub fn set_mode(&mut self, mode: VolumeDisplay) {
        self.display = Some(mode);
        self.percent = mode == VolumeDisplay::Percent;
    }
    pub fn control_width(&self) -> f32 {
        let rail = f32::from(self.width) + 20.;
        match self.mode() {
            VolumeDisplay::Slider => rail,
            VolumeDisplay::Percent => 60.,
            VolumeDisplay::Both => rail + if self.read_only_percent { 36. } else { 60. },
        }
    }
}

#[test]
fn compact_strip_reserves_room_for_controls_and_keeps_original_art_size() {
    let mut player = Player::default();
    assert_eq!(player.strip_height(48., 78.), 84.);
    player.height = Some(60);
    let compact = player.fitted();
    assert_eq!((compact.cover, compact.cover_width), (36, 36));
    assert_eq!(compact.strip_height(36., 78.), 60.);
    assert!(compact.play_size() <= 36.);
    assert_eq!(compact.strip_height(48., 78.), 72.);
    player.height = Some(78);
    assert_eq!(player.fitted().cover, 48);
}
