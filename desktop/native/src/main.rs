#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
use eframe::egui::{self, *};
use rodio::{Decoder, OutputStream, Sink, Source};
use std::{
    collections::{HashMap, HashSet},
    sync::{mpsc, Arc},
    time::Duration,
};
use yandex::*;
mod artwork;
mod audio;
#[cfg(windows)]
mod hotkeys;
#[allow(dead_code)]
mod icons;
mod lines;
mod lyrics;
mod media;
mod music;
mod network;
mod oauth;
mod ui;
mod wave;
#[allow(dead_code)]
mod yandex;
use icons::*;
type Update = Box<dyn FnOnce(&mut App) + Send>;
#[derive(Debug, Default, Clone, PartialEq)]
enum Page {
    #[default]
    Home,
    Search,
    Wave,
    Liked,
    Collection,
    Library,
    Stats,
    Local,
    Queue,
    Settings,
    Lyrics,
    Playlist(i64, i64),
    Artist(String),
    Album(String),
    Track(String),
    Similar(String),
    Disliked,
}
#[derive(Default)]
struct Content {
    genres: String,
    bio: String,
    details: String,
    neuro: Vec<NeuroItemDto>,
    hits: Vec<lines::LineMatch>,
    station: Option<StationInfoDto>,
    title: String,
    cover: Option<String>,
    tracks: Vec<TrackDto>,
    albums: Vec<AlbumBriefDto>,
    artists: Vec<ArtistDto>,
    origin: String,
    translated: Vec<String>,
    translation_requested: Option<usize>,
    writers: Vec<String>,
    lyrics: Vec<LyricsLineDto>,
    session: Option<String>,
}
#[derive(Default)]
struct Player {
    station: String,
    output: Option<rodio::OutputStreamHandle>,
    stream: Option<OutputStream>,
    sink: Option<Sink>,
    queue: Vec<TrackDto>,
    index: usize,
    serial: u64,
    position_bias: i64,
    stream_label: String,
    loading: bool,
    shuffle: bool,
    repeat: u8,
    muted: bool,
    wave: Option<String>,
    fetching: bool,
}
#[derive(serde::Serialize, serde::Deserialize)]
#[serde(default)]
struct Prefs {
    app_font: usize,
    mini_top: bool,
    mini_width: f32,
    mini_wave: bool,
    motion: bool,
    show_search: bool,
    show_covers: bool,
    show_local: bool,
    autoplay: bool,
    lyrics_follow: bool,
    lyrics_size: f32,
    text: ui::LyricsStyle,
    delays: HashMap<String, i64>,
    player_height: f32,
    padding: f32,
    eq: [i8; 10],
    eq_on: bool,
    stats: Vec<Play>,
    track_stats: bool,
    censor: bool,
    censor_badge: bool,
    censor_original: HashSet<String>,
    global_keys: bool,
    #[cfg(windows)]
    global_bindings: hotkeys::Bindings,
    shortcuts: bool,
    cache_size: usize,
    show_playlists: bool,

    volume: f32,
    accent: [u8; 3],
    width: f32,
    folder: String,
    history: Vec<(String, String, u64)>,
    quality: String,
}
impl Default for Prefs {
    fn default() -> Self {
        Self {
            app_font: 0,
            mini_top: true,
            mini_width: 396.,
            mini_wave: true,
            motion: true,
            show_search: true,
            show_covers: true,
            show_local: true,
            autoplay: true,
            lyrics_follow: true,
            lyrics_size: 36.,
            text: Default::default(),
            delays: Default::default(),
            player_height: 78.,
            padding: 32.,
            eq: [0; 10],
            eq_on: false,
            stats: vec![],
            track_stats: true,
            censor: false,
            censor_badge: true,
            censor_original: HashSet::new(),
            global_keys: false,
            #[cfg(windows)]
            global_bindings: hotkeys::defaults(),
            shortcuts: true,
            cache_size: 160,
            show_playlists: true,
            volume: 0.6,
            accent: [255, 181, 158],
            width: 230.,
            folder: String::new(),
            history: vec![],
            quality: "high".into(),
        }
    }
}
fn prefs_path() -> Option<std::path::PathBuf> {
    std::env::var_os("APPDATA")
        .or_else(|| std::env::var_os("HOME"))
        .map(|v| {
            std::path::PathBuf::from(v)
                .join(".mashiro")
                .join("native.json")
        })
}
#[derive(serde::Serialize, serde::Deserialize, Clone, Default)]
struct Play {
    #[serde(default)]
    artist_id: String,
    at: i64,
    id: String,
    title: String,
    by: String,
    cover: Option<String>,
    seconds: f64,
}
#[derive(Default)]
struct View {
    #[cfg(windows)]
    keys: hotkeys::GlobalKeys,
    by_line: bool,
    full_size: Option<Vec2>,
    was_maximized: bool,
    font: usize,
    station: String,
    stations: Vec<(String, String)>,
    section: usize,
    days: usize,
    sort: [bool; 2],
    reset: bool,
    clear: bool,
    last_tick: Option<f64>,
    persisted: f64,
    active: Option<u64>,
    create: bool,
    public: bool,
    creating: bool,
    drawer: bool,
    fullscreen: bool,
    spectrum: [f32; 32],
    playlists_cache: HashMap<(i64, i64), Vec<TrackDto>>,
    playlist_play_rev: u64,
    lyric_font: String,
    lyrics_options: bool,
    artwork: artwork::Background,
    last_lyric: Option<usize>,
    entered: f64,
}
struct App {
    view: View,
    meter: Arc<audio::Meter>,
    wave_fx: wave::Wave,
    palettes: HashMap<String, wave::Palette>,
    ctx: Context,
    tx: mpsc::Sender<Update>,
    rx: mpsc::Receiver<Update>,
    api: Arc<Yandex>,
    uid: i64,
    name: String,
    login: bool,
    manual: bool,
    token: String,
    code: String,
    busy: bool,
    auth_rev: u64,
    auto_wave: bool,
    new_list: String,
    page: Page,
    back: Vec<(Page, String, String)>,
    rev: u64,
    content: Content,
    loading: bool,
    error: String,
    query: String,
    filter: String,
    tab: usize,
    playlists: Vec<PlaylistDto>,
    liked: HashSet<String>,
    local: Vec<TrackDto>,
    player: Player,
    prefs: Prefs,
    images: HashMap<String, Option<TextureHandle>>,
    limit: Arc<tokio::sync::Semaphore>,
    logo: TextureHandle,
}
fn key() -> Result<keyring::Entry, String> {
    keyring::Entry::new("mashiro.music", "yandex").map_err(|e| e.to_string())
}
fn pixels(img: image::DynamicImage) -> ColorImage {
    let img = img.to_rgba8();
    ColorImage::from_rgba_unmultiplied([img.width() as _, img.height() as _], img.as_raw())
}
impl App {
    fn new(ctx: Context) -> Self {
        ui::style(&ctx);
        let (tx, rx) = mpsc::channel();
        let prefs = prefs_path()
            .and_then(|p| std::fs::read(p).ok())
            .and_then(|b| serde_json::from_slice(&b).ok())
            .unwrap_or_default();
        let logo = ctx.load_texture(
            "logo",
            pixels(image::load_from_memory(include_bytes!("../icon.png")).unwrap()),
            Default::default(),
        );
        let mut a = Self::from_prefs(ctx, prefs, logo, tx, rx);
        if !std::env::args().any(|s| s == "--offline") {
            if let Ok(t) = key().and_then(|k| k.get_password().map_err(|e| e.to_string())) {
                a.authenticate(t, false)
            }
        } else {
            a.offline()
        }
        a
    }
    fn from_prefs(
        ctx: Context,
        prefs: Prefs,
        logo: TextureHandle,
        tx: mpsc::Sender<Update>,
        rx: mpsc::Receiver<Update>,
    ) -> Self {
        Self {
            ctx,
            tx,
            rx,
            api: Arc::new(Yandex::new("")),
            uid: 0,
            name: String::new(),
            login: true,
            manual: false,
            token: String::new(),
            code: String::new(),
            busy: false,
            view: View {
                station: "user:onyourwave".into(),
                stations: vec![("user:onyourwave".into(), "Моя волна".into())],
                ..Default::default()
            },
            meter: Arc::default(),
            wave_fx: Default::default(),
            palettes: HashMap::new(),
            auth_rev: 0,
            auto_wave: false,
            new_list: String::new(),
            page: Page::Home,
            back: vec![],
            rev: 0,
            content: Content::default(),
            loading: false,
            error: String::new(),
            query: String::new(),
            filter: String::new(),
            tab: 0,
            playlists: vec![],
            liked: HashSet::new(),
            local: vec![],
            player: Player::default(),
            prefs,
            images: HashMap::new(),
            limit: Arc::new(tokio::sync::Semaphore::new(5)),
            logo,
        }
    }
    fn save_prefs(&self) {
        if let Some(p) = prefs_path() {
            if let Ok(bytes) = serde_json::to_vec(&self.prefs) {
                let _ = std::fs::create_dir_all(p.parent().unwrap());
                let _ = std::fs::write(p, bytes);
            }
        }
    }
    fn task<T: Send + 'static>(
        &self,
        f: impl std::future::Future<Output = Result<T, String>> + Send + 'static,
        apply: impl FnOnce(&mut App, Result<T, String>) + Send + 'static,
    ) {
        let tx = self.tx.clone();
        let ctx = self.ctx.clone();
        tokio::spawn(async move {
            let result = f.await;
            let _ = tx.send(Box::new(move |a| apply(a, result)));
            ctx.request_repaint();
        });
    }
    fn offline(&mut self) {
        self.cancel();
        self.login = false;
        self.name = "Локально".into();
        self.load(Page::Local, "Локальная музыка");
        if !self.prefs.folder.is_empty() {
            self.scan(self.prefs.folder.clone())
        }
    }
    fn cancel(&mut self) {
        oauth::oauth_cancel();
        self.view.playlists_cache.clear();
        self.auth_rev += 1;
        self.busy = false;
        self.code.clear();
        self.token.clear();
        self.error.clear();
    }
    fn device(&mut self) {
        self.cancel();
        self.busy = true;
        let rev = self.auth_rev;
        let tx = self.tx.clone();
        let ctx = self.ctx.clone();
        self.task(
            oauth::oauth_device_start(move |d| {
                let _ = tx.send(Box::new(move |a| {
                    if rev == a.auth_rev {
                        a.code = d.user_code;
                        let _ = webbrowser::open("https://oauth.yandex.ru/device");
                    }
                }));
                ctx.request_repaint();
            }),
            move |a, r| {
                if rev == a.auth_rev {
                    match r {
                        Ok(t) => a.authenticate(t, true),
                        Err(e) => {
                            a.cancel();
                            a.error = e;
                        }
                    }
                }
            },
        );
    }
    fn authenticate(&mut self, t: String, save: bool) {
        self.cancel();
        self.busy = true;
        let rev = self.auth_rev;
        let api = Arc::new(Yandex::new(t.trim()));
        self.task(
            async move {
                let (p, id) = api.account_status().await?;
                Ok((p, id, api))
            },
            move |a, r| {
                if rev != a.auth_rev {
                    return;
                }
                a.busy = false;
                match r {
                    Err(e) => {
                        a.error = if e == "AUTH_REJECTED" {
                            "Токен недействителен".into()
                        } else {
                            e
                        }
                    }
                    Ok((p, id, api)) => {
                        a.api = api.clone();
                        a.uid = id;
                        a.name = p.display_name.or(p.login).unwrap_or_default();
                        a.login = false;
                        a.manual = false;
                        a.back.clear();
                        a.load(Page::Home, "Главное");
                        if save
                            && key()
                                .and_then(|k| k.set_password(t.trim()).map_err(|e| e.to_string()))
                                .is_err()
                        {
                            a.error = "Не удалось сохранить вход в системном хранилище".into();
                        }
                        let y = api.clone();
                        a.task(async move { y.playlists(id).await }, move |a, r| {
                            if a.auth_rev == rev {
                                match r {
                                    Ok(v) => a.playlists = v,
                                    Err(e) => a.error = e,
                                }
                            }
                        });
                        a.task(async move { api.liked_ids(id).await }, move |a, r| {
                            if a.auth_rev == rev {
                                match r {
                                    Ok(v) => a.liked = v.into_iter().collect(),
                                    Err(e) => a.error = e,
                                }
                            }
                        });
                    }
                }
            },
        );
    }
    fn logout(&mut self) {
        media::clear();
        if self.uid != 0 {
            match key().and_then(|k| match k.delete_credential() {
                Ok(()) | Err(keyring::Error::NoEntry) => Ok(()),
                Err(e) => Err(e.to_string()),
            }) {
                Err(e) => {
                    self.error = e;
                    return;
                }
                Ok(()) => {}
            }
        }
        self.cancel();
        self.rev += 1;
        self.player = Player {
            serial: self.player.serial + 1,
            ..Default::default()
        };
        self.api = Arc::new(Yandex::new(""));
        self.uid = 0;
        self.name.clear();
        self.login = true;
        self.playlists.clear();
        self.view = View {
            station: "user:onyourwave".into(),
            stations: vec![("user:onyourwave".into(), "Моя волна".into())],
            ..Default::default()
        };
        self.liked.clear();
        self.content = Content::default();
        self.back.clear();
        self.query.clear();
        self.new_list.clear();
        self.images.clear();
        self.page = Page::Home;
    }
    fn open(&mut self, page: Page, title: &str) {
        if self.uid == 0 && !matches!(page, Page::Local | Page::Lyrics) {
            return;
        }
        if self.page != page && !self.login {
            self.back.push((
                self.page.clone(),
                self.content.title.clone(),
                self.query.clone(),
            ));
        }
        self.load(page, title);
    }
    fn load(&mut self, page: Page, title: &str) {
        if self.uid == 0 && !matches!(page, Page::Local | Page::Lyrics) {
            return;
        }
        self.auto_wave = false;
        self.rev += 1;
        let rev = self.rev;
        self.view.entered = self.ctx.input(|i| i.time);
        self.view.last_lyric = None;
        if page != Page::Lyrics && self.view.fullscreen {
            self.ctx
                .send_viewport_cmd(ViewportCommand::Fullscreen(false));
            self.view.fullscreen = false;
        }
        self.view.create = false;
        self.page = page.clone();
        self.error.clear();
        self.filter.clear();
        self.tab = 0;
        self.content = Content {
            title: title.into(),
            ..Default::default()
        };
        self.loading = false;
        let cache_key = if let Page::Playlist(u, k) = page {
            Some((u, k))
        } else {
            None
        };
        if let Some(tracks) = cache_key.and_then(|k| self.view.playlists_cache.get(&k)) {
            self.content.tracks = tracks.clone();
        }
        match page {
            Page::Local => {
                self.content.tracks = self.local.clone();
                return;
            }
            Page::Queue => {
                self.content.tracks = self.player.queue.clone();
                self.content.session = self.player.wave.clone();
                return;
            }
            Page::Stats | Page::Settings => return,
            Page::Search if self.query.trim().is_empty() => return,
            Page::Playlist(u, k) => {
                self.content.cover = self
                    .playlists
                    .iter()
                    .find(|p| p.kind == k && p.owner_uid.unwrap_or(self.uid) == u)
                    .and_then(|p| p.cover_url.clone())
            }
            _ => {}
        }
        if self.uid == 0 {
            if page == Page::Lyrics {
                return;
            }
            self.error = "Для доступа к Яндекс Музыке войди в аккаунт".into();
            return;
        }
        let api = self.api.clone();
        let uid = self.uid;
        let q = self.query.trim().to_owned();
        let by_line = self.view.by_line;
        let station_id = self.view.station.clone();
        if page == Page::Wave && self.view.stations.len() == 1 {
            let y = api.clone();
            let auth = self.auth_rev;
            self.task(async move { y.wheel().await }, move |a, r| {
                if auth == a.auth_rev {
                    if let Ok(items) = r {
                        for item in items {
                            let id = item.station.unwrap_or(item.id);
                            if !id.is_empty() && !a.view.stations.iter().any(|v| v.0 == id) {
                                a.view.stations.push((id, item.name));
                            }
                        }
                    }
                }
            });
        }
        let track = self.current().cloned().unwrap_or_default();
        let source = self.prefs.text.provider;
        let known_track = if let Page::Track(ref id) = page {
            self.player.queue.iter().find(|t| t.id == *id).cloned()
        } else {
            None
        };
        self.loading = self.content.tracks.is_empty();
        self.task(
            async move {
                let mut c = Content::default();
                match page {
                    Page::Home => {
                        let (albums, neuro) = tokio::join!(api.new_releases(), api.neuro_items());
                        c.neuro = neuro.unwrap_or_default();
                        c.albums = if c.neuro.is_empty() {
                            albums?
                        } else {
                            albums.unwrap_or_default()
                        };
                    }
                    Page::Search => {
                        if by_line {
                            c.hits = lines::search_lyric_line(
                                q,
                                vec!["genius".into(), "netease".into()],
                            )
                            .await?;
                            return Ok(c);
                        }
                        let s = api.search(&q).await?;
                        c.tracks = s.tracks;
                        c.artists = s.artists;
                        c.albums = s.albums;
                    }
                    Page::Liked => c.tracks = api.liked_tracks(uid).await?,
                    Page::Disliked => {
                        c.tracks = api.tracks_by_ids(&api.disliked_ids(uid).await?).await?
                    }
                    Page::Collection => {
                        c.albums = api.liked_albums(uid).await?;
                        c.artists = api.liked_artists(uid).await?;
                    }
                    Page::Library => {
                        let (likes, lists) =
                            tokio::try_join!(api.liked_ids(uid), api.playlists(uid))?;
                        let mut ids = likes;
                        for batch in lists
                            .iter()
                            .filter(|p| p.owner_uid.unwrap_or(uid) == uid)
                            .map(|p| p.kind.to_string())
                            .collect::<Vec<_>>()
                            .chunks(40)
                        {
                            for list in api.playlists_track_ids(uid, &batch.join(",")).await? {
                                ids.extend(list.track_ids);
                            }
                        }
                        let mut seen = HashSet::new();
                        ids.retain(|id| seen.insert(id.clone()));
                        c.tracks = api.tracks_by_ids(&ids).await?;
                    }
                    Page::Playlist(u, k) => c.tracks = api.playlist_tracks(u, k).await?,
                    Page::Artist(id) => {
                        let (info, tracks) = tokio::join!(api.artist(&id), api.artist_tracks(&id));
                        if let Ok(ar) = info {
                            c.cover = ar.cover_url;
                            c.bio = ar.description.unwrap_or_default();
                            c.genres = ar
                                .genres
                                .into_iter()
                                .take(3)
                                .collect::<Vec<_>>()
                                .join(" / ");
                            c.albums = ar.albums;
                            c.details = ar
                                .listeners
                                .map(|n| format!("{n} слушателей в месяц"))
                                .unwrap_or_default();
                            if let Some(n) = ar.likes {
                                if !c.details.is_empty() {
                                    c.details.push_str("  ·  ")
                                }
                                c.details.push_str(&format!("{n} лайков"));
                            }
                            c.tracks = tracks.unwrap_or(ar.tracks);
                        } else {
                            c.tracks = tracks?;
                        }
                    }
                    Page::Track(id) => {
                        let meta = api.track_info(&id).await;
                        if let Ok(m) = meta {
                            c.details = [m.album, m.year.map(|v| v.to_string()), m.genre, m.label]
                                .into_iter()
                                .flatten()
                                .collect::<Vec<_>>()
                                .join("  ·  ");
                        }
                        if let Some(t) = known_track {
                            c.cover = t.cover_url.clone();
                            c.tracks.insert(0, t);
                        } else if let Ok(mut tracks) = api.tracks_by_ids(&[id.clone()]).await {
                            if let Some(t) = tracks.pop() {
                                c.cover = t.cover_url.clone();
                                c.tracks.insert(0, t);
                            }
                        }
                    }
                    Page::Album(id) => {
                        let album = api.album(&id).await?;
                        c.tracks = album.tracks;
                        c.cover = album.cover_url;
                    }
                    Page::Similar(id) => c.tracks = api.similar_tracks(&id).await?,
                    Page::Wave => {
                        let (wave, station) = tokio::join!(
                            api.wave_session(&station_id, None, &[], None, None),
                            api.station_info(&station_id)
                        );
                        c.station = station.ok();
                        let w = wave?;
                        c.tracks = w.tracks;
                        c.session = w.radio_session_id;
                    }
                    Page::Lyrics => {
                        crate::lyrics::load(&api, &track, source, &mut c).await?;
                    }
                    _ => {}
                }
                Ok(c)
            },
            move |a, r| {
                if rev == a.rev {
                    a.loading = false;
                    match r {
                        Ok(mut c) => {
                            c.title = std::mem::take(&mut a.content.title);
                            c.cover = c.cover.or(a.content.cover.take());
                            if let Some(key) = cache_key {
                                if a.view.playlists_cache.len() >= 16 {
                                    if let Some(k) = a.view.playlists_cache.keys().next().copied() {
                                        a.view.playlists_cache.remove(&k);
                                    }
                                }
                                a.view.playlists_cache.insert(key, c.tracks.clone());
                            }
                            if matches!(a.page, Page::Track(_)) {
                                if let Some(t) = a.content.tracks.first() {
                                    c.tracks.retain(|x| x.id != t.id);
                                    c.cover = c.cover.or(a.content.cover.take());
                                    c.tracks.insert(0, t.clone());
                                }
                            }
                            a.content = c;
                            if a.auto_wave {
                                a.auto_wave = false;
                                a.start(0)
                            }
                        }
                        Err(e) => a.error = e,
                    }
                }
            },
        );
    }
}
#[tokio::main(worker_threads = 3)]
async fn main() -> eframe::Result {
    let icon = eframe::icon_data::from_png_bytes(include_bytes!("../icon.png")).unwrap();
    let viewport = ViewportBuilder::default()
        .with_inner_size([1200., 760.])
        .with_min_inner_size([880., 560.])
        .with_decorations(false)
        .with_icon(icon);
    eframe::run_native(
        "mashiro",
        eframe::NativeOptions {
            viewport,
            ..Default::default()
        },
        Box::new(|cc| Ok(Box::new(App::new(cc.egui_ctx.clone())))),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn formats_playback_time() {
        assert_eq!(music::clock(-1), "0:00");
        assert_eq!(music::clock(123456), "2:03");
        assert_eq!(music::clock(3661000), "61:01");
    }
    #[test]
    fn preferences_are_backward_compatible() {
        let p: Prefs = serde_json::from_str(r#"{"volume":0.25}"#).unwrap();
        assert_eq!(p.volume, 0.25);
        assert_eq!(p.width, 230.);
        assert_eq!(p.accent, [255, 181, 158]);
    }
    #[test]
    fn timestamps_are_sorted() {
        let lines = yandex::parse_lrc("[00:03.50]вторая\n[00:01.25]первая");
        assert_eq!(lines[0].time_ms, 1250);
        assert_eq!(lines[1].text, "вторая");
    }
    #[test]
    fn scans_and_decodes_local_wav() {
        let dir = std::env::temp_dir().join(format!("mashiro-wav-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("Проверка.WAV");
        let mut wav = b"RIFF".to_vec();
        wav.extend(16036u32.to_le_bytes());
        wav.extend(b"WAVEfmt ");
        wav.extend(16u32.to_le_bytes());
        wav.extend(1u16.to_le_bytes());
        wav.extend(1u16.to_le_bytes());
        wav.extend(8000u32.to_le_bytes());
        wav.extend(16000u32.to_le_bytes());
        wav.extend(2u16.to_le_bytes());
        wav.extend(16u16.to_le_bytes());
        wav.extend(b"data");
        wav.extend(16000u32.to_le_bytes());
        wav.resize(16044, 0);
        std::fs::write(&path, wav).unwrap();
        let tracks = music::scan_folder(dir.to_string_lossy().into_owned()).unwrap();
        let d = Decoder::new(std::io::BufReader::new(std::fs::File::open(&path).unwrap())).unwrap();
        assert_eq!(d.count(), 8000);
        std::fs::remove_file(path).unwrap();
        std::fs::remove_dir(dir).unwrap();
        assert_eq!(tracks.len(), 1);
        assert_eq!(tracks[0].title, "Проверка");
        assert_eq!(tracks[0].duration_ms, Some(1000));
    }
}
