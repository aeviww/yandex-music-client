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

    /// Updates a track in every cached playlist that is loaded in memory.
    pub(super) fn update_tracks(&mut self, change: impl Fn(&mut [TrackDto]) -> bool) {
        let keys: Vec<_> = self.playlists.keys().copied().collect();
        for key in keys {
            if self.playlists.get_mut(&key).is_some_and(|tracks| change(tracks)) {
                self.write(&playlist_file(key), &self.playlists[&key]);
            }
        }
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
        crate::disk::flush();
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
        let bytes = match serde_json::to_vec(data) {
            Ok(bytes) if bytes.len() as u64 <= ENTRY_LIMIT => bytes,
            _ => return eprintln!("Не удалось сохранить кеш каталога: {name}"),
        };
        let (dir, name) = (dir.clone(), name.to_owned());
        crate::disk::later(move || {
            let result = (|| -> io::Result<()> {
                fs::create_dir_all(&dir)?;
                let mut file = tempfile::NamedTempFile::new_in(&dir)?;
                file.write_all(&bytes)?;
                file.persist(dir.join(&name)).map_err(|error| error.error)?;
                Ok(())
            })();
            match result {
                Ok(()) => prune(&dir, &name),
                Err(error) => eprintln!("Не удалось сохранить кеш каталога: {error}"),
            }
        });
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
