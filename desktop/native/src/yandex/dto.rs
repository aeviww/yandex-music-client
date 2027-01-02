use serde::{Deserialize, Serialize};

#[derive(Deserialize, Serialize, Clone, PartialEq, Eq)]
pub struct ArtistDto {
    pub id: String,
    pub name: String,
    pub cover_url: Option<String>,
}

#[derive(Deserialize, Serialize, Clone, Default, PartialEq, Eq)]
#[serde(default)]
pub struct TrackDto {
    pub id: String,
    pub title: String,
    pub artists: Vec<ArtistDto>,
    pub album_id: Option<String>,
    pub album_title: Option<String>,
    pub cover_url: Option<String>,
    pub video_url: Option<String>,
    pub cover_url_large: Option<String>,
    pub duration_ms: Option<i64>,
    pub preview_duration_ms: Option<i64>,
    pub smart_preview: bool,
    pub available: bool,
    /// A user's own file rather than a catalog track.
    pub uploaded: bool,
    /// Account that uploaded the file, when Yandex reports it.
    pub uploader: Option<i64>,
}

#[derive(Serialize, Clone, Default)]
pub struct TrackInfoDto {
    pub track_id: String,
    pub title: String,
    pub version: Option<String>,
    pub label: Option<String>,
    pub source: Option<String>,
    pub artists: Vec<String>,
    pub composers: Vec<String>,
    pub lyricists: Vec<String>,
    pub album: Option<String>,
    pub year: Option<i64>,
    pub release_date: Option<String>,
    pub genre: Option<String>,
    pub duration_ms: Option<i64>,
    pub explicit: bool,
}

#[derive(Serialize)]
pub struct ProfileDto {
    pub uid: Option<i64>,
    pub login: Option<String>,
    pub display_name: Option<String>,
    pub avatar_url: Option<String>,
    pub has_plus: bool,
}

#[derive(Serialize)]
pub struct PlaylistTracksDto {
    pub kind: i64,
    pub track_ids: Vec<String>,
}

#[derive(Deserialize, Serialize, Clone, PartialEq, Eq)]
pub struct PlaylistDto {
    pub kind: i64,
    pub title: String,
    pub track_count: i64,
    pub cover_url: Option<String>,
    pub owner_uid: Option<i64>,
}

#[derive(Serialize, Clone)]
pub struct LyricsLineDto {
    pub time_ms: i64,
    pub text: String,
}

#[derive(Serialize, Clone)]
pub struct LyricsDto {
    pub track_id: String,
    pub synced: bool,
    pub lines: Vec<LyricsLineDto>,
    pub writers: Vec<String>,
}

#[derive(Serialize, Clone)]
pub struct StreamDto {
    pub track_id: String,
    pub url: String,
    pub codec: String,
    pub bitrate: i64,
    pub source: String,
}

#[derive(Serialize)]
pub struct StationDto {
    pub id: String,
    pub name: String,
    pub color: Option<String>,
    pub icon_url: Option<String>,
}

#[derive(Clone, Serialize)]
pub struct WheelItemDto {
    pub id: String,
    pub kind: String,
    pub name: String,
    pub description: Option<String>,
    pub cover_url: Option<String>,
    pub color: Option<String>,
    pub station: Option<String>,
    pub artists: Vec<ArtistDto>,
    #[serde(skip)]
    pub(crate) feedback: Option<super::wheel::WheelItemRef>,
}

#[derive(Deserialize, Clone, Serialize, PartialEq, Eq)]
pub struct AlbumBriefDto {
    pub id: String,
    pub title: String,
    pub artist: String,
    pub cover_url: Option<String>,
    pub year: Option<i64>,
}

#[derive(Serialize)]
pub struct AlbumPageDto {
    pub id: String,
    pub title: String,
    pub cover_url: Option<String>,
    pub color: Option<String>,
    pub year: Option<i64>,
    pub genre: Option<String>,
    pub artists: Vec<ArtistDto>,
    pub tracks: Vec<TrackDto>,
}

#[derive(Serialize)]
pub struct TrailerDto {
    pub title: String,
    pub tracks: Vec<TrackDto>,
}

#[derive(Clone, PartialEq, Eq, Serialize, serde::Deserialize)]
pub struct ArtistLinkDto {
    pub title: String,
    pub href: String,
    pub kind: String,
    pub network: Option<String>,
}

#[derive(Serialize)]
pub struct ArtistPageDto {
    pub donation: Option<serde_json::Value>,
    pub clips: Vec<serde_json::Value>,
    pub labels: Vec<String>,
    pub id: String,
    pub name: String,
    pub cover_url: Option<String>,
    pub description: Option<String>,
    pub listeners: Option<i64>,
    pub likes: Option<i64>,
    pub tracks_count: Option<i64>,
    pub albums_count: Option<i64>,
    pub links: Vec<ArtistLinkDto>,
    pub genres: Vec<String>,
    pub tracks: Vec<TrackDto>,
    pub albums: Vec<AlbumBriefDto>,
    pub covers: Vec<String>,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize)]
pub enum SearchCategory { Tracks, Artists, Albums, Playlists }

#[derive(Serialize)]
pub struct SearchDto {
    pub tracks: Vec<TrackDto>,
    pub artists: Vec<ArtistDto>,
    pub albums: Vec<AlbumBriefDto>,
    pub playlists: Vec<PlaylistDto>,
    pub order: Vec<SearchCategory>,
}

#[derive(Serialize)]
pub struct WaveResponse {
    pub station_id: String,
    pub radio_session_id: Option<String>,
    pub batch_id: Option<String>,
    #[serde(skip)]
    pub(crate) stale: bool,
    pub tracks: Vec<TrackDto>,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct StationOptionDto {
    pub value: String,
    pub name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub serialized_seed: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub unspecified: Option<bool>,
}

#[derive(Serialize)]
pub struct StationInfoDto {
    pub id: String,
    pub name: String,
    pub language: Option<String>,
    pub mood_energy: Option<String>,
    pub diversity: Option<String>,
    pub languages: Vec<StationOptionDto>,
    pub moods: Vec<StationOptionDto>,
    pub diversities: Vec<StationOptionDto>,
}

#[derive(Serialize)]
pub struct NeuroItemDto {
    pub id: String,
    pub title: String,
    pub cover_url: Option<String>,
    pub color: Option<String>,
    pub text_color: Option<String>,
}

#[derive(Serialize)]
pub struct NeuroStreamDto {
    pub title: String,
    pub subtitle: String,
    pub cover_url: Option<String>,
    pub color: Option<String>,
    pub stream_url: String,
}

#[derive(Serialize, Clone)]
pub struct ConcertLocationDto {
    pub id: i64,
    pub name: String,
}

#[derive(Serialize, Clone)]
pub struct ConcertMinPriceDto {
    pub value: Option<i64>,
    pub currency: Option<String>,
    pub currency_symbol: Option<String>,
}

#[derive(Serialize, Clone)]
pub struct MetroStationDto {
    pub title: String,
    pub line_color: Option<String>,
}

#[derive(Serialize, Clone)]
pub struct ConcertBriefDto {
    pub id: String,
    pub title: String,
    pub city: Option<String>,
    pub place: Option<String>,
    pub address: Option<String>,
    pub datetime: Option<String>,
    pub content_rating: Option<String>,
    pub image_url: Option<String>,
    pub afisha_url: Option<String>,
    pub data_session_id: Option<String>,
    pub min_price: Option<ConcertMinPriceDto>,
    pub event_type: Option<String>,
}

#[derive(Serialize, Clone)]
pub struct ConcertPlaceDto {
    pub place: Option<String>,
    pub city: Option<String>,
    pub address: Option<String>,
    pub metro_stations: Vec<MetroStationDto>,
    pub map_image_url: Option<String>,
    pub map_url: Option<String>,
}

#[derive(Serialize)]
pub struct ConcertPageDto {
    pub id: String,
    pub title: String,
    pub artist_id: Option<String>,
    pub artist_name: Option<String>,
    pub artist_cover_url: Option<String>,
    pub city: Option<String>,
    pub place: Option<String>,
    pub address: Option<String>,
    pub datetime: Option<String>,
    pub content_rating: Option<String>,
    pub image_url: Option<String>,
    pub afisha_url: Option<String>,
    pub data_session_id: Option<String>,
    pub color: Option<String>,
    pub covers: Vec<String>,
    pub description: Option<String>,
    pub description_source: Option<String>,
    pub min_price: Option<ConcertMinPriceDto>,
    pub venue: Option<ConcertPlaceDto>,
    pub artist_tracks: Vec<TrackDto>,
    pub artist_concerts: Vec<ConcertBriefDto>,
}
