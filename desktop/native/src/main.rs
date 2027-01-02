#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
use eframe::egui::{self, *};
use rodio::{Decoder, OutputStream, Sink, Source};
use std::{
    collections::{HashMap, HashSet},
    sync::{mpsc, Arc},
    time::Duration,
};
use yandex::*;
mod app;
mod artists;
mod share;
mod replacement;
mod undo;
mod updates;
mod artwork;
mod image_cache;
mod audio;
mod ducking;
mod analytics;
mod catalog_cache;
mod choices;
mod discord;
mod disk;
#[cfg(windows)]
mod hotkeys;
#[allow(dead_code)]
mod icons;
mod lines;
mod lyrics;
mod media;
mod music;
mod slopless;
mod social;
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
use ui::Tone;
mod wave;
mod web_login;
mod theme_link;
#[allow(dead_code)]
mod yandex;
use icons::*;
type Update = Box<dyn FnOnce(&mut App) + Send>;
#[derive(Debug, Default, Clone, PartialEq, Eq, Hash)]
enum Page {
    #[default]
    Home,
    Search,
    Mix(MixTarget),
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
    mix_sections: Vec<MixSection>,
    topics: Vec<TrackTopic>,
    topic_selection: HashSet<String>,
    topics_loading: bool,
    topics_failed: bool,
    genres: String,
    related_artists: Vec<ArtistDto>,
    bio: String,
    artist_profile: navigation::ArtistProfile,
    details: String,
    neuro: Vec<NeuroItemDto>,
    hits: Vec<lines::LineMatch>,
    station: Option<StationInfoDto>,
    title: String,
    cover: Option<String>,
    photos: Vec<String>,
    tracks: Vec<TrackDto>,
    library: ui::LibraryIndex,
    albums: Vec<AlbumBriefDto>,
    artists: Vec<ArtistDto>,
    search_playlists: Vec<PlaylistDto>,
    search_order: Vec<SearchCategory>,
    search_query: String,
    next_tracks: Option<usize>,
    fetching_tracks: bool,
    origin: String,
    translated: Vec<String>,
    translation_requested: Option<usize>,
    writers: Vec<String>,
    lyrics: Vec<LyricsLineDto>,
    session: Option<String>,
    wave_seeds: Vec<String>,
    wave_batches: HashMap<String, String>,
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
    wave_seeds: Vec<String>,
    wave_seen: Vec<String>,
    wave_played: HashSet<String>,
    wave_sessions: HashMap<String, String>,
    wave_job_session: Option<String>,
    wave_started: Option<u64>,
    wave_start_pos: Option<i64>,
    wave_ended: Option<u64>,
    wave_announced: HashSet<String>,
    wave_feedback: Option<tokio::sync::mpsc::UnboundedSender<music::WaveFeedbackJob>>,
    wave_batches: HashMap<String, String>,
    session_saved_at: f64,
    ai_pending: HashSet<String>,
    ai_attempted: HashSet<String>,
    ai_handled: HashSet<String>,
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
    /// Pages of this session: they open at once and refresh behind.
    visited: HashMap<Page, Content>,
    /// When every cover was last drawn.
    image_use: HashMap<String, u64>,
    mixes: Vec<Mix>,
    mix_rows: HashMap<(i64, MixTarget), Result<Arc<Vec<MixPlaylist>>, String>>,
    mix_loading: HashSet<(i64, MixTarget)>,
    mixes_loading: bool,
    genre_catalog: Vec<Genre>,
    genres_loading: bool,
    genres_error: Option<String>,
    genres_expanded: bool,
    favourites: artists::Favourites,
    upload: ui::PlaylistUpload,
    share: ui::ShareDialog,
    replacements: ui::ReplacementDialog,
    export_open: bool,
    exporting: bool,
    export_status: String,
    queue_filter: String,
    pending_actions: Vec<undo::Pending>,
    notices: ui::Notices,
    playlist_offsets: HashMap<(i64, i64, i64), f32>,
    playlist_scroll_rev: Option<u64>,
    catalog_actions: ui::CatalogActions,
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
    scale: f32,
    app_font_file: String,
    station: String,
    wave_recent: std::collections::VecDeque<String>,
    stations: Vec<(String, String)>,
    wheel: navigation::WheelRecommendations,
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
    pending_tracks: HashMap<(i64, i64), Vec<TrackDto>>,
    playlist_edits: HashSet<(i64, i64)>,
    track_edit: Option<ui::TrackEdit>,
    rating_pending: HashSet<String>,
    rating_queued: HashMap<String, music::RatingIntent>,
    rating_rows: HashMap<(String, Page), music::RatingRow>,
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
    web_login: Option<web_login::Request>,
    theme_catalog: ui::ThemeCatalog,
    ducking: ducking::Monitor,
    updates: updates::State,
    tray: tray::Tray,
    discord: discord::Discord,
    analytics: analytics::Analytics,
    together: together::Together,
    invites: together::invites::Invites,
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
    avatar: Option<String>,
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
    disliked: HashSet<String>,
    rating_rev: u64,
    local: Vec<TrackDto>,
    player: Player,
    studio: ui::studio::Studio,
    prefs: Prefs,
    choices: std::cell::RefCell<choices::Choices>,
    social: social::Social,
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
#[tokio::main(worker_threads = 3)]
async fn main() -> eframe::Result {
    if theme_link::forward().await || web_login::link::forward().await || social::forward().await {
        return Ok(());
    }
    #[cfg(any(windows, target_os = "linux"))]
    std::thread::spawn(|| {
        if let Err(error) = theme_link::register() {
            eprintln!("mashiro URL: {error}");
        }
    });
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
