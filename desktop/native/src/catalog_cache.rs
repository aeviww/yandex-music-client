use crate::{navigation::CachedArtistPage, Page, PlaylistDto, TrackDto};
use serde::{de::DeserializeOwned, Serialize};
use std::{
    collections::HashMap,
    fs::{self, File},
    hash::Hash,
    io::{self, BufReader, Write},
    path::{Path, PathBuf},
};

const ENTRY_LIMIT: u64 = 16 * 1024 * 1024;
const DISK_LIMIT: u64 = 64 * 1024 * 1024;
const FILE_LIMIT: usize = 128;
const PLAYLIST_INDEX: &str = "playlists.json";

#[derive(Default)]
pub(super) struct CatalogCache {
    dir: Option<PathBuf>,
    playlists: HashMap<(i64, i64), Vec<TrackDto>>,
    artists: HashMap<Page, CachedArtistPage>,
}

impl CatalogCache {
    pub(super) fn for_account(root: &Path, uid: i64) -> Self {
        Self {
            dir: (uid > 0).then(|| root.join("native-catalog-v1").join(uid.to_string())),
            ..Self::default()
        }
    }

    pub(super) fn playlist_index(&self) -> Option<Vec<PlaylistDto>> {
        self.read(PLAYLIST_INDEX)
    }

    pub(super) fn save_playlist_index(&self, lists: &[PlaylistDto]) {
        self.write(PLAYLIST_INDEX, lists);
    }

    pub(super) fn playlist(&mut self, key: (i64, i64)) -> Option<&[TrackDto]> {
        if !self.playlists.contains_key(&key) {
            let tracks = self.read(&playlist_file(key))?;
            remember(&mut self.playlists, key, tracks, 16);
        }
        self.playlists.get(&key).map(Vec::as_slice)
    }

    pub(super) fn save_playlist(&mut self, key: (i64, i64), tracks: &[TrackDto]) {
        if self.playlists.get(&key).map(Vec::as_slice) == Some(tracks) {
            return;
        }
        self.write(&playlist_file(key), tracks);
        remember(&mut self.playlists, key, tracks.to_vec(), 16);
    }

    pub(super) fn artist(&mut self, page: &Page) -> Option<&CachedArtistPage> {
        if !self.artists.contains_key(page) {
            let data = self.read(&artist_file(page)?)?;
            remember(&mut self.artists, page.clone(), data, 24);
        }
        self.artists.get(page)
    }

    pub(super) fn save_artist(&mut self, page: Page, data: CachedArtistPage) {
        if self.artists.get(&page) == Some(&data) {
            return;
        }
        if let Some(name) = artist_file(&page) {
            self.write(&name, &data);
        }
        remember(&mut self.artists, page, data, 24);
    }

    pub(super) fn clear(&mut self) {
        self.playlists.clear();
        self.artists.clear();
        if let Some(dir) = &self.dir {
            for entry in cache_files(dir) {
                let _ = fs::remove_file(entry.path());
            }
        }
    }

    fn read<T: DeserializeOwned>(&self, name: &str) -> Option<T> {
        let file = File::open(self.dir.as_ref()?.join(name)).ok()?;
        if file.metadata().ok()?.len() > ENTRY_LIMIT {
            return None;
        }
        serde_json::from_reader(BufReader::new(file)).ok()
    }

    fn write(&self, name: &str, data: &(impl Serialize + ?Sized)) {
        let Some(dir) = &self.dir else { return };
        let result = (|| -> io::Result<()> {
            let bytes = serde_json::to_vec(data)?;
            if bytes.len() as u64 > ENTRY_LIMIT {
                return Err(io::Error::other("Запись кеша слишком большая"));
            }
            fs::create_dir_all(dir)?;
            let mut file = tempfile::NamedTempFile::new_in(dir)?;
            file.write_all(&bytes)?;
            file.persist(dir.join(name)).map_err(|error| error.error)?;
            Ok(())
        })();
        if let Err(error) = result {
            eprintln!("Не удалось сохранить кеш каталога: {error}");
        } else {
            prune(dir, name);
        }
    }
}

fn remember<K: Eq + Hash + Clone, V>(cache: &mut HashMap<K, V>, key: K, value: V, limit: usize) {
    if !cache.contains_key(&key) && cache.len() >= limit {
        if let Some(old) = cache.keys().next().cloned() {
            cache.remove(&old);
        }
    }
    cache.insert(key, value);
}

fn playlist_file((owner, kind): (i64, i64)) -> String {
    format!("playlist-{owner}-{kind}.json")
}

fn artist_file(page: &Page) -> Option<String> {
    let (region, id) = match page {
        Page::Artist(id) => ("artist", id),
        Page::ArtistTracks(id) => ("artist-tracks", id),
        Page::ArtistAlbums(id) => ("artist-albums", id),
        _ => return None,
    };
    (id.len() <= 80).then(|| format!("{region}-{}.json", hex::encode(id)))
}

fn cache_files(dir: &Path) -> impl Iterator<Item = fs::DirEntry> {
    fs::read_dir(dir)
        .into_iter()
        .flatten()
        .filter_map(Result::ok)
        .filter(|entry| {
            entry.file_type().is_ok_and(|kind| kind.is_file())
                && entry.path().extension().is_some_and(|ext| ext == "json")
        })
}

fn prune(dir: &Path, written: &str) {
    let mut total = 0;
    let mut files = 0;
    let mut older = Vec::new();
    for file in cache_files(dir) {
        if let Ok(meta) = file.metadata() {
            total += meta.len();
            files += 1;
            let name = file.file_name();
            if name != written && name != PLAYLIST_INDEX {
                older.push((meta.modified().ok(), meta.len(), file.path()));
            }
        }
    }
    if total > DISK_LIMIT || files > FILE_LIMIT {
        older.sort_unstable_by_key(|(modified, _, _)| *modified);
        for (_, bytes, path) in older {
            if total <= DISK_LIMIT && files <= FILE_LIMIT {
                break;
            }
            if fs::remove_file(path).is_ok() {
                total -= bytes;
                files -= 1;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sidebar_and_playlists_survive_restart_and_remain_account_scoped() {
        let root = tempfile::tempdir().unwrap();
        let playlist = PlaylistDto {
            kind: 8,
            title: "Мой плейлист".into(),
            track_count: 1,
            cover_url: None,
            owner_uid: Some(12),
        };
        let track = |id: &str| TrackDto {
            id: id.into(),
            ..Default::default()
        };
        let key = (12, 8);
        let mut first = CatalogCache::for_account(root.path(), 12);
        first.save_playlist_index(&[playlist]);
        first.save_playlist(key, &[track("old")]);
        drop(first);

        let mut reopened = CatalogCache::for_account(root.path(), 12);
        assert_eq!(reopened.playlist_index().unwrap()[0].title, "Мой плейлист");
        assert_eq!(reopened.playlist(key).unwrap()[0].id, "old");
        reopened.save_playlist(key, &[track("new")]);
        drop(reopened);
        assert_eq!(
            CatalogCache::for_account(root.path(), 12)
                .playlist(key)
                .unwrap()[0]
                .id,
            "new"
        );

        let mut other = CatalogCache::for_account(root.path(), 13);
        assert!(other.playlist_index().is_none());
        assert!(other.playlist(key).is_none());
        other.save_playlist(key, &[track("other")]);
        CatalogCache::for_account(root.path(), 12).clear();
        assert!(CatalogCache::for_account(root.path(), 12)
            .playlist(key)
            .is_none());
        assert!(CatalogCache::for_account(root.path(), 12)
            .playlist_index()
            .is_none());
        assert_eq!(
            CatalogCache::for_account(root.path(), 13)
                .playlist(key)
                .unwrap()[0]
                .id,
            "other"
        );
    }

    #[test]
    fn a_corrupt_entry_does_not_invalidate_other_cached_pages() {
        let root = tempfile::tempdir().unwrap();
        let mut cache = CatalogCache::for_account(root.path(), 19);
        let profile = Page::Artist("300".into());
        cache.save_artist(profile.clone(), CachedArtistPage::default());
        cache.save_playlist((19, 9), &[]);
        let dir = cache.dir.as_ref().unwrap();
        fs::write(dir.join(playlist_file((19, 9))), b"{invalid").unwrap();
        let mut restarted = CatalogCache::for_account(root.path(), 19);
        assert!(restarted.playlist((19, 9)).is_none());
        assert!(restarted.artist(&profile).is_some());
        restarted.save_playlist((19, 9), &[]);
        assert!(CatalogCache::for_account(root.path(), 19)
            .playlist((19, 9))
            .unwrap()
            .is_empty());
    }
}
