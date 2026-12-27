use crate::{App, Page, TrackDto};
use std::collections::HashSet;

pub(crate) type PlaylistEntries = Vec<(String, String)>;

pub(crate) fn entries(queue: &[TrackDto]) -> PlaylistEntries {
    let mut seen = HashSet::new();
    queue
        .iter()
        .filter(|track| {
            !track.id.is_empty() && !track.id.starts_with("local:") && seen.insert(&track.id)
        })
        .map(|track| {
            let album = track
                .album_id
                .as_deref()
                .filter(|id| !id.is_empty())
                .unwrap_or(&track.id);
            (track.id.clone(), album.to_owned())
        })
        .collect()
}

impl App {
    pub(crate) fn create_queue_playlist(&mut self, title: String, tracks: PlaylistEntries) {
        let api = self.api.clone();
        let uid = self.uid;
        let auth = self.auth_rev;
        self.view.creating = true;
        self.error.clear();
        self.task(
            async move { api.playlist_create(uid, &title, false).await },
            move |app, result| {
                if app.auth_rev != auth {
                    return;
                }
                app.view.creating = false;
                match result {
                    Ok(playlist) => {
                        let kind = playlist.kind;
                        app.prefs
                            .pending_queue_playlists
                            .entry(uid)
                            .or_default()
                            .insert(kind, tracks);
                        app.playlists.retain(|entry| {
                            entry.kind != kind || entry.owner_uid.unwrap_or(uid) != uid
                        });
                        app.playlists.insert(0, playlist);
                        app.view.catalog_cache.save_playlist_index(&app.playlists);
                        app.view.catalog_cache.save_playlist((uid, kind), &[]);
                        app.view.create = false;
                        app.view.queue_playlist_tracks = None;
                        app.recover_queue_playlist(kind);
                    }
                    Err(error) => app.error = error,
                }
            },
        );
    }

    pub(crate) fn recover_queue_playlist(&mut self, kind: i64) {
        if self.view.saving_queue || self.uid == 0 {
            return;
        }
        let uid = self.uid;
        let Some(tracks) = self
            .prefs
            .pending_queue_playlists
            .get(&uid)
            .and_then(|pending| pending.get(&kind))
            .cloned()
        else {
            return;
        };
        if let Err(error) = self.try_save_prefs() {
            self.error = format!("Не удалось сохранить данные для восстановления: {error}");
            return;
        }
        let api = self.api.clone();
        let auth = self.auth_rev;
        self.view.saving_queue = true;
        self.view.queue_saved = None;
        self.error.clear();
        self.task(
            async move {
                let expected = || tracks.iter().map(|(id, _)| id);
                let existing = api.playlist_tracks(uid, kind).await?;
                if existing.iter().map(|track| &track.id).eq(expected()) {
                    return Ok(existing);
                }
                if !existing.is_empty() {
                    return Err("Состав плейлиста изменился. Проверь треки в плейлисте.".into());
                }
                api.playlist_insert_many(uid, kind, 0, &tracks, true)
                    .await?;
                let saved = api.playlist_tracks(uid, kind).await?;
                if saved.iter().map(|track| &track.id).ne(expected()) {
                    return Err("Сервер пока не подтвердил состав плейлиста".into());
                }
                Ok(saved)
            },
            move |app, result| {
                if app.auth_rev != auth {
                    return;
                }
                app.view.saving_queue = false;
                match result {
                    Ok(tracks) => {
                        if let Some(pending) = app.prefs.pending_queue_playlists.get_mut(&uid) {
                            pending.remove(&kind);
                        }
                        app.save_prefs();
                        if let Some(playlist) = app
                            .playlists
                            .iter_mut()
                            .find(|list| list.kind == kind && list.owner_uid.unwrap_or(uid) == uid)
                        {
                            playlist.track_count = tracks.len() as i64;
                            app.view.queue_saved = Some(playlist.title.clone());
                        }
                        app.view.catalog_cache.save_playlist((uid, kind), &tracks);
                        app.view.catalog_cache.save_playlist_index(&app.playlists);
                        if app.page == Page::Playlist(uid, kind) {
                            // Invalidate a concurrent page load so it cannot overwrite the verified list.
                            app.rev += 1;
                            app.loading = false;
                            app.view.refreshing_catalog = false;
                            app.content.tracks = tracks;
                        }
                    }
                    Err(error) => {
                        app.error = format!(
                            "Очередь не сохранена: {error}. Открой плейлист и проверь сохранение."
                        );
                    }
                }
            },
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exports_first_occurrence_of_each_catalog_track() {
        let tracks = [
            ("1", Some("42")),
            ("local:1", None),
            ("1", Some("99")),
            ("2", None),
        ]
        .map(|(id, album)| TrackDto {
            id: id.into(),
            album_id: album.map(str::to_owned),
            ..TrackDto::default()
        });
        assert_eq!(
            entries(&tracks),
            [("1".into(), "42".into()), ("2".into(), "2".into())]
        );
    }
}
