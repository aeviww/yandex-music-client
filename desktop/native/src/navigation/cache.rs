//! Account-scoped catalogue cache and artist snapshots.
use super::*;

#[derive(Default, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub(crate) struct ArtistProfile {
    pub links: Vec<ArtistLinkDto>,
    pub genres: Vec<String>,
    pub listeners: Option<i64>,
    pub likes: Option<i64>,
    pub tracks: Option<i64>,
    pub albums: Option<i64>,
}

#[derive(Default, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub(crate) struct CachedArtistPage {
    title: String,
    cover: Option<String>,
    photos: Vec<String>,
    bio: String,
    profile: ArtistProfile,
    genres: String,
    details: String,
    pub(crate) tracks: Vec<TrackDto>,
    albums: Vec<AlbumBriefDto>,
}

impl CachedArtistPage {
    pub(super) fn from_content(content: &Content) -> Self {
        Self {
            title: content.title.clone(),
            cover: content.cover.clone(),
            photos: content.photos.clone(),
            bio: content.bio.clone(),
            profile: content.artist_profile.clone(),
            genres: content.genres.clone(),
            details: content.details.clone(),
            tracks: content.tracks.clone(),
            albums: content.albums.clone(),
        }
    }

    pub(super) fn matches(&self, content: &Content) -> bool {
        (self.title.is_empty() || self.title == content.title)
            && self.cover == content.cover
            && self.photos == content.photos
            && self.bio == content.bio
            && self.profile == content.artist_profile
            && self.genres == content.genres
            && self.details == content.details
            && self.tracks == content.tracks
            && self.albums == content.albums
    }

    pub(super) fn restore(&self, content: &mut Content) {
        if !self.title.is_empty() {
            content.title.clone_from(&self.title);
        }
        content.cover.clone_from(&self.cover);
        content.photos.clone_from(&self.photos);
        content.bio.clone_from(&self.bio);
        content.artist_profile.clone_from(&self.profile);
        content.genres.clone_from(&self.genres);
        content.details.clone_from(&self.details);
        content.tracks.clone_from(&self.tracks);
        content.albums.clone_from(&self.albums);
    }
}

impl App {
    pub(crate) fn remember_artist_tracks(&mut self, id: String, tracks: Vec<TrackDto>) {
        self.view.catalog_cache.save_artist(
            Page::ArtistTracks(id),
            CachedArtistPage {
                tracks,
                ..Default::default()
            },
        );
    }

    pub(super) fn restore_catalog_cache(&mut self, page: &Page, content: &mut Content) -> bool {
        let cache_key = if let Page::Playlist(owner, kind) = *page {
            Some((owner, kind))
        } else {
            None
        };
        let cached_tracks = cache_key.and_then(|key| self.view.catalog_cache.playlist(key));
        if let Some(tracks) = cached_tracks {
            content.tracks = tracks.to_vec();
            true
        } else if let Some(cached) = self.view.catalog_cache.artist(page) {
            cached.restore(content);
            true
        } else if let Page::ArtistAlbums(id) = page {
            let profile = self.view.catalog_cache.artist(&Page::Artist(id.clone()));
            if let Some(profile) = profile.filter(|profile| !profile.albums.is_empty()) {
                content.albums.clone_from(&profile.albums);
                true
            } else {
                false
            }
        } else {
            false
        }
    }

}
