use super::*;

pub(crate) struct TrackEdit {
    id: String,
    original: (String, String),
    title: String,
    artist: String,
    busy: bool,
    error: String,
}

impl TrackEdit {
    pub(super) fn new(track: &TrackDto) -> Self {
        let (title, artist) = (track.title.clone(), artist(track));
        Self {
            id: track.id.clone(),
            original: (title.clone(), artist.clone()),
            title,
            artist,
            busy: false,
            error: String::new(),
        }
    }

    fn valid(&self) -> bool {
        let (title, artist) = (self.title.trim(), self.artist.trim());
        !title.is_empty()
            && !artist.is_empty()
            && (title != self.original.0 || artist != self.original.1)
    }
}

fn rename(tracks: &mut [TrackDto], id: &str, title: &str, name: &str) -> bool {
    let mut changed = false;
    for track in tracks.iter_mut().filter(|track| track.id == id) {
        track.title = title.into();
        if artist(track) != name {
            track.artists = vec![ArtistDto { id: String::new(), name: name.into(), cover_url: None }];
        }
        changed = true;
    }
    changed
}

impl App {
    pub(super) fn can_edit_track(&self, track: &TrackDto) -> bool {
        // Without uploader data, only the user's own playlists suggest ownership.
        let own_page = matches!(self.page, Page::Playlist(owner, _) if owner == self.uid);
        self.uid > 0
            && track.uploaded
            && track.uploader.map_or(own_page, |uid| uid == self.uid)
    }

    fn apply_track_edit(&mut self, id: &str, title: &str, name: &str) {
        rename(&mut self.content.tracks, id, title, name);
        rename(&mut self.player.queue, id, title, name);
        rename(&mut self.view.track_pins.tracks, id, title, name);
        for content in self.view.visited.values_mut() {
            rename(&mut content.tracks, id, title, name);
        }
        for tracks in self.view.pending_tracks.values_mut() {
            rename(tracks, id, title, name);
        }
        let mut pinned = false;
        for tracks in self.prefs.pinned_tracks.values_mut() {
            pinned |= rename(tracks, id, title, name);
        }
        if pinned {
            self.save_prefs();
        }
        self.view
            .catalog_cache
            .update_tracks(|tracks| rename(tracks, id, title, name));
    }

    pub(super) fn track_edit_dialog(&mut self, ctx: &Context) {
        let Some(mut edit) = self.view.track_edit.take() else {
            return;
        };
        let mut save = false;
        let mut close = false;
        let modal = Modal::new(Id::new("edit-uploaded-track"))
            .frame(dialog().inner_margin(20))
            .show(ctx, |ui| {
                ui.set_width(320_f32.min((ctx.screen_rect().width() - 48.).max(180.)));
                label(ui, "Изменить трек", 20., true, ink());
                ui.add_space(12.);
                let mut submitted = false;
                ui.add_enabled_ui(!edit.busy, |ui| {
                    for (name, value) in [
                        ("Название", &mut edit.title),
                        ("Исполнитель", &mut edit.artist),
                    ] {
                        label(ui, name, 12., false, ink_dim());
                        let input = ui.add(
                            TextEdit::singleline(value)
                                .desired_width(f32::INFINITY)
                                .hint_text(name),
                        );
                        submitted |=
                            input.lost_focus() && ctx.input(|i| i.key_pressed(Key::Enter));
                        ui.add_space(8.);
                    }
                });
                if !edit.error.is_empty() {
                    ui.label(RichText::new(&edit.error).color(danger()));
                    ui.add_space(8.);
                }
                ui.horizontal(|ui| {
                    if edit.busy {
                        ui.spinner();
                        ui.label("Сохранение…");
                        return;
                    }
                    close = secondary(ui, "Отмена");
                    let valid = edit.valid();
                    save = ui.add_enabled_ui(valid, |ui| primary(ui, "Сохранить")).inner
                        || (valid && submitted);
                });
            });
        if !edit.busy && (close || modal.should_close()) && !save {
            return;
        }
        if save {
            edit.busy = true;
            edit.error.clear();
            self.send_track_edit(&edit);
        }
        self.view.track_edit = Some(edit);
    }

    fn send_track_edit(&mut self, edit: &TrackEdit) {
        let api = self.api.clone();
        let auth = self.auth_rev;
        let id = edit.id.clone();
        let (title, name) = (edit.title.trim().to_owned(), edit.artist.trim().to_owned());
        let request = (id.clone(), name.clone(), title.clone());
        self.task(
            async move { api.ugc_track_change(&request.0, &request.1, &request.2).await },
            move |app, result| {
                if app.auth_rev == auth {
                    app.finish_track_edit(&id, &title, &name, result);
                }
            },
        );
    }

    fn finish_track_edit(&mut self, id: &str, title: &str, name: &str, result: Result<(), String>) {
        match result {
            Ok(()) => {
                self.apply_track_edit(id, title, name);
                self.view.track_edit = None;
            }
            Err(error) => {
                if let Some(edit) = &mut self.view.track_edit {
                    edit.busy = false;
                    edit.error = error;
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn track(uploader: Option<i64>) -> TrackDto {
        TrackDto {
            id: "7c1f-52".into(),
            title: "track01".into(),
            uploaded: true,
            uploader,
            ..Default::default()
        }
    }

    fn client() -> App {
        let ctx = Context::default();
        let logo = ctx.load_texture(
            "test",
            ColorImage::new([1, 1], Color32::WHITE),
            Default::default(),
        );
        let (tx, rx) = mpsc::channel();
        let mut app = App::from_prefs(ctx, Prefs::default(), logo, tx, rx);
        app.uid = 1;
        app
    }

    #[test]
    fn only_own_uploads_are_editable() {
        let mut app = client();
        assert!(app.can_edit_track(&track(Some(1))));
        assert!(!app.can_edit_track(&track(Some(2))));
        assert!(!app.can_edit_track(&track(None)));
        app.page = Page::Playlist(1, 9);
        assert!(app.can_edit_track(&track(None)));
        assert!(!app.can_edit_track(&TrackDto { id: "3".into(), ..Default::default() }));
    }

    #[test]
    fn success_updates_every_copy_and_failure_keeps_the_draft() {
        let mut app = client();
        app.content.tracks = vec![track(Some(1))];
        app.player.queue = vec![track(Some(1))];
        app.view.catalog_cache.save_playlist((1, 9), &[track(Some(1))]);
        let mut edit = TrackEdit::new(&track(Some(1)));
        assert!(!edit.valid());
        edit.title = "Гроза".into();
        assert!(!edit.valid());
        edit.artist = "Север".into();
        assert!(edit.valid());
        edit.busy = true;
        app.view.track_edit = Some(edit);

        app.finish_track_edit("7c1f-52", "Гроза", "Север", Err("offline".into()));
        let edit = app.view.track_edit.as_ref().unwrap();
        assert!(!edit.busy && edit.error == "offline" && edit.title == "Гроза");
        assert_eq!(app.content.tracks[0].title, "track01");

        app.finish_track_edit("7c1f-52", "Гроза", "Север", Ok(()));
        assert!(app.view.track_edit.is_none());
        let cached = app.view.catalog_cache.playlist((1, 9)).unwrap()[0].clone();
        for row in [&app.content.tracks[0], &app.player.queue[0], &cached] {
            assert_eq!((row.title.as_str(), artist(row).as_str()), ("Гроза", "Север"));
        }
    }
}
