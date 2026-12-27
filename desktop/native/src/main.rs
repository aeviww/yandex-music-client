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
mod image_cache;
mod audio;
mod catalog_cache;
mod discord;
#[cfg(windows)]
mod hotkeys;
#[allow(dead_code)]
mod icons;
mod lines;
mod lyrics;
mod media;
mod music;
mod navigation;
mod network;
mod oauth;
mod preferences;
mod queue_playlist;
mod queues;
use preferences::{prefs_path, Prefs};
mod together;
mod track_pins;
mod tray;
mod ui;
mod wave;
#[allow(dead_code)]
mod yandex;
use icons::*;
type Update = Box<dyn FnOnce(&mut App) + Send>;
#[derive(Debug, Default, Clone, PartialEq, Eq, Hash)]
enum Page {
    #[default]
    Home,
    Search,
    Wave,
    Liked,
    Pinned,
    Collection,
    Library,
    Stats,
    Local,
    Queue,
    Settings,
    Lyrics,
    Playlist(i64, i64),
    Artist(String),
    ArtistTracks(String),
    ArtistAlbums(String),
    Album(String),
    Similar(String),
    Disliked,
}
#[derive(Default)]
struct Content {
    genres: String,
    related_artists: Vec<ArtistDto>,
    bio: String,
    artist_profile: navigation::ArtistProfile,
    details: String,
    neuro: Vec<NeuroItemDto>,
    wheel: Vec<WheelItemDto>,
    hits: Vec<lines::LineMatch>,
    station: Option<StationInfoDto>,
    title: String,
    cover: Option<String>,
    photos: Vec<String>,
    tracks: Vec<TrackDto>,
    library: ui::LibraryIndex,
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
    stream_status: Option<Arc<media::StreamStatus>>,
    prepared: Option<(media::TrackRequest, media::Prepared)>,
    prefetch: Option<media::Prefetch>,
    shuffle_next: Option<usize>,
    wave_prefetch_serial: Option<u64>,
    wave_advance: bool,
    stream_label: String,
    loading: bool,
    shuffle: bool,
    repeat: u8,
    muted: bool,
    wave: Option<String>,
    fetching: bool,
}
#[derive(serde::Serialize, serde::Deserialize, Clone, Default)]
struct Play {
    #[serde(default)]
    artist_id: String,
    #[serde(default)]
    album_id: Option<String>,
    at: i64,
    id: String,
    title: String,
    by: String,
    cover: Option<String>,
    seconds: f64,
}
#[derive(Default)]
struct View {
    artist_details_open: bool,
    queue_playlist_tracks: Option<queue_playlist::PlaylistEntries>,
    saving_queue: bool,
    queue_saved: Option<String>,
    queues: queues::Queues,
    track_pins: track_pins::TrackPins,
    #[cfg(windows)]
    keys: hotkeys::GlobalKeys,
    by_line: bool,
    library_filters: ui::LibraryFilters,
    full_size: Option<Vec2>,
    font: usize,
    app_font_file: String,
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
    room_dock_expanded: bool,
    fullscreen: bool,
    spectrum: [f32; 32],
    playlist_edits: HashSet<(i64, i64)>,
    rating_pending: HashSet<String>,
    artist_menu_art: HashMap<String, Option<String>>,
    catalog_cache: catalog_cache::CatalogCache,
    refreshing_catalog: bool,
    artist_play_pending: Option<(String, u64)>,
    playlist_play_rev: u64,
    lyric_font: String,
    lyrics_options: bool,
    artwork: artwork::Background,
    artwork_viewer: Option<ui::ArtworkViewer>,
    last_lyric: Option<usize>,
    entered: f64,
}
struct App {
    tray: tray::Tray,
    discord: discord::Discord,
    together: together::Together,
    native_window: bool,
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
        let mut prefs: Prefs = prefs_path()
            .and_then(|p| std::fs::read(p).ok())
            .and_then(|b| serde_json::from_slice(&b).ok())
            .unwrap_or_default();
        prefs.restore_classic_defaults();
        let logo = ctx.load_texture(
            "logo",
            pixels(image::load_from_memory(include_bytes!("../icon.png")).unwrap()),
            Default::default(),
        );
        let mut a = Self::from_prefs(ctx, prefs, logo, tx, rx);
        a.native_window = true;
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
            tray: Default::default(),
            discord: Default::default(),
            together: Default::default(),
            native_window: false,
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
        self.view.catalog_cache = Default::default();
        self.view.playlist_edits.clear();
        self.view.rating_pending.clear();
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
                        if let Some(root) =
                            prefs_path().as_deref().and_then(std::path::Path::parent)
                        {
                            a.view.catalog_cache =
                                catalog_cache::CatalogCache::for_account(root, id);
                        }
                        a.playlists = a.view.catalog_cache.playlist_index().unwrap_or_default();
                        a.name = p.display_name.or(p.login).unwrap_or_default();
                        a.login = false;
                        a.manual = false;
                        a.back.clear();
                        a.load_track_pins();
                        if a.prefs.censor {
                            a.refresh_censor_catalog();
                        }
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
                                    Ok(lists) => {
                                        a.warm_artwork(lists.iter().filter_map(|p| p.cover_url.clone()), 64);
                                        if a.playlists != lists {
                                            a.view.catalog_cache.save_playlist_index(&lists);
                                            a.playlists = lists;
                                        }
                                    }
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
        self.leave_together();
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
    #[tokio::test]
    #[ignore = "uses the signed-in Mashiro account and the live Yandex Music API"]
    async fn live_saved_account() {
        let token = key()
            .and_then(|entry| entry.get_password().map_err(|e| e.to_string()))
            .expect("Mashiro has no usable saved session");
        let api = Yandex::new(&token);
        let (_, uid) = api
            .account_status()
            .await
            .expect("Yandex Music rejected the saved session");
        assert!(uid > 0);
        api.playlists(uid)
            .await
            .expect("Could not read the user's playlists");
        api.device_queues("f9b9ae2f-4977-4a56-989e-15b78b501638")
            .await
            .expect("Could not list the user's device queues");
    }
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
        assert_eq!(p.accent, [255, 40, 133]);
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
